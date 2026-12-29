# Architecture

## Approved architecture

```text
Cloudflare
  → Nginx
    ├── Static assets
    ├── Astro SSR — official Node adapter, standalone mode
    │     └── Server-side requests to Laravel Rust
    ├── Laravel Rust API and CMS
    │     └── SQLite and persistent media
    └── Admin routes
```

- One GitHub repository and one coordinated Ubuntu VPS application.
- Astro owns public rendering and SSR; it does not rebuild for CMS publishing.
- Laravel Rust owns the database, business logic, APIs, validation, sessions, CMS operations, product order requests, and future cart/payment-checkout functionality.
- SQLite and uploaded media use persistent storage outside release directories.
- systemd will manage the Astro Node and Laravel Rust processes in production.

## Frontend/backend communication

Astro makes server-side requests to the public Laravel Rust API. Browser catalog updates use the same Astro routes and replace only catalog regions. The product Order Now form posts to the same-origin Astro `/order-requests` endpoint, which forwards validated form data to `POST /api/v1/orders`; no browser cross-origin API call or cart script is required. Backend credentials, session secrets, database paths, and private media paths are never exposed to browser JavaScript.

The local default API origin is `http://127.0.0.1:8000/api/v1`; `PUBLIC_API_URL` configures another environment. Production same-origin proxying and media URL behavior must be verified before deployment.

The Homepage admin-login icon uses `PUBLIC_ADMIN_URL` when explicitly configured. Otherwise, a local API origin derives the corresponding backend `/login` URL, while a non-local deployment uses the same-origin `/login` proxy. No backend credentials or secrets are placed in frontend code.

### Current modules

```text
backend/src/models.rs          Typed database models and relationships
backend/src/catalog.rs         Published catalog queries, filters, facets, sorting, pagination
backend/src/blogs.rs           Published-only blog listing/detail queries and public-media projection
backend/src/orders.rs          Validated no-payment order-request creation and database snapshots
backend/src/cms/registry.rs    Registered page templates and typed section/global schemas
backend/src/cms/documents.rs   CMS JSON validation and form/old-input conversion
backend/src/cms/api.rs         Published-only page/global API projections
backend/src/contracts.rs       Public API response contracts
backend/src/routes/api.rs      Public /api/v1 routes
backend/src/admin/             Authentication and CMS handlers
backend/resources/views/       MiniJinja admin templates
backend/public/admin.js        Delegated sidebar, confirmation, and repeater behavior
backend/public/media-picker.js Media-library selection, removal, and drag-and-drop upload
backend/public/media-picker.css Picker dialog and image-field presentation
backend/database/migrations/   Forward-only SQLite migrations
backend/database/seeders/      Idempotent catalog/content import
frontend/src/services/         Catalog, CMS, and blog API adapters with network-only fallback
frontend/src/pages/blogs.astro SSR blog listing with disabled empty-body placeholders
frontend/src/pages/blogs/      SSR content-ready blog detail pages
frontend/src/pages/products/   SSR product detail pages and native Order Now forms
frontend/src/pages/order-requests.ts Same-origin order-request form endpoint
frontend/src/utils/orderRequest.ts Order-form flash-state parsing
frontend/src/utils/cms.ts      Typed CMS content helpers
frontend/src/layouts/          Global Header/Footer SSR loading
frontend/src/components/       Existing public design components
```

## Registered pages and content schemas

A registered template has a unique `template_id`, name, route slug, schema version, supported section types, and JSON content schema. `page_templates` stores the registration; `pages` stores page metadata/publication state; `page_sections` stores ordered, enabled/disabled typed JSON section documents.

The initial registry contains:

- `home` for the Astro `/` Homepage, with hero, quick actions, inventory preview, categories, fresh arrivals, services, and photos sections.
- `inventory` for `/inventory`, with inventory heading, catalog controls, and product results sections.
- `product_detail` for the reusable `/products/{slug}` template, with `product_summary` and `product_information` sections. The CMS page is stored as `product-details`; live product names, images, prices, specifications, and availability still come from the catalog API.

`pages.body` remains only for legacy, non-registered pages. Registered pages use `page_sections.content` as their canonical content and do not duplicate it in `body`.

For the Homepage `inventory_preview` section, `content.limit = 0` means all published products; a positive number limits the preview. The current local Homepage uses `0`. Quick-filter chips are suggestions rather than active filters, and reset links use normal navigation so they cannot be left in a stale AJAX filter state.

Future page registration is explicit, not automatic route discovery:

1. Develop the Astro route and reusable section components.
2. Add a backend `TemplateDefinition` and typed section/field schemas in `backend/src/cms/registry.rs`.
3. Add initial section documents if needed.
4. Add the corresponding Astro renderer using the existing CMS helpers/service layer.
5. Run the idempotent seeder and verify CMS editing plus published-only API behavior.

Do not store arbitrary HTML or raw Astro source as the main content mechanism. MiniJinja and Astro escape CMS values; no `|safe` rendering is used for untrusted content.

## Blog module

Blogs use a dedicated `blogs` table and `backend/src/blogs.rs` service rather than the registered `pages`/`page_sections` template system. `/blogs` and `/blogs/{slug}` use the existing global Astro Header/Footer. The three current homepage cards are seeded as published placeholders with empty bodies; listing cards stay non-linked until body content exists, and detail API/frontend routes return unavailable for empty bodies. The Homepage does not make an additional blog API request. CMS blog routes use the same `ensure_permission` service as future AI/MCP authorization.

## Global Header and Footer

`global_content` stores singleton Header/Footer JSON documents with `draft`, `published`, and `unpublished` states and schema versions. Dedicated admin screens manage logos, display settings, navigation, dropdown links, CTA, contact information, repeated link groups, legal links, and visibility. Header social preview rows for Facebook, Instagram, and YouTube are editable with blank URLs; blank rows are not persisted as fake destinations, while real URLs use the existing published Header/API integration. `frontend/src/components/SocialIcon.astro` renders the appropriate platform SVG for saved links and retains a text fallback for other platforms.

Astro's layout fetches both documents on every SSR request with `cache: no-store`. Publishing therefore changes subsequent public responses without rebuilding or redeploying Astro. Draft/unpublished documents are not returned by public APIs. A valid `404` is treated as unpublished/missing content, not as permission to show stale mock content; only a network failure uses the design-preview fallback. Product detail pages use the homepage header/footer variants so they share the same global CMS documents and responsive behavior.

## CMS media library picker

The reusable MiniJinja field macros in `backend/resources/views/admin/media/field.html` add image controls to registered page sections, repeated content, Header/Footer logos, product images, and category images. `backend/public/media-picker.js` opens one shared dialog, loads `GET /admin/media/library`, and submits drag-and-drop or file-browser uploads to `POST /admin/media/library/upload` with the existing session CSRF token.

Public URL fields (pages and Header/Footer) only select public assets and force Public uploads. Product/category media-ID fields retain support for authorized private assets; private files are never exposed through the public `/media/{id}` route. The library response contains presentation metadata only, not disk names or storage paths. Both the Media index and picker use `previewUrl`: Astro-owned `/images/...` previews use the optional non-secret `FRONTEND_URL` setting (locally `http://127.0.0.1:4321`; `frontend/astro.config.mjs` binds the dev server to the CMS host for same-site browser requests), while private thumbnails use authenticated inline `/admin/media/{id}/preview` responses. Stored public content URLs are not rewritten.

## Product order requests

Astro product detail pages post native Order Now forms through the same-origin `/order-requests` endpoint to `POST /api/v1/orders`. The backend requires name, email, and phone; the phone payload separates `phone_country_code` from the national number and defaults API requests without a prefix to `+1`. Server-side validation normalizes the complete phone to `+<country-code><national-digits>` before transactional storage. Product availability and price snapshots are read from SQLite in the backend; browser-supplied prices are ignored. The flow adds no cart or payment behavior. The reusable `product_detail` CMS template is loaded as `product-details`; its published sections provide editable labels, visibility, and ordering while the catalog remains authoritative for each product. Authenticated administrators can move orders through `processing` (shown as **In process**) and then `completed` using CSRF-protected `POST /admin/orders/{id}/status` requests; invalid transitions are rejected.

## Publishing and caching

CMS writes occur in database transactions and add payloads to `content_versions`. Public page/global queries filter on `status = 'published'`; public section queries also exclude disabled sections. Dynamic product, order-request, checkout, and unpublished content must not be aggressively cached. A production cache-invalidation policy for affected pages/listings, prices, and stock remains to be implemented and verified.

## Catalog behavior

- Filtering, pagination, sorting, and facet counts are server-side.
- Selections within a filter group use OR; different groups use AND.
- Facet counts use disjunctive filtering and retain selected zero-count options.
- Approved sorting includes featured, newest, price ascending/descending, and name ascending/descending. Call-for-Price products follow numeric prices in price sorting and are excluded from numeric ranges.
- Astro consumes the existing `CatalogService` abstraction through an API adapter. Mock data is used only when the backend is unreachable; valid empty responses and API errors are not silently replaced with mock data.

## RBAC and future AI/MCP authorization

`backend/src/rbac.rs` is the reusable authorization service for CMS handlers and future AI/MCP tools. It resolves an active user's explicit roles, role grants, and individual `allow`/`deny` overrides. Explicit deny wins for ordinary users; an explicit Super Admin role always resolves to the complete permission catalog so the last administrator cannot be accidentally locked out. Suspended users resolve to no permissions.

The seeded roles are Super Admin, Admin, Moderator, and Product Manager. Permissions are grouped into dashboard, products, categories, brands, conditions, pages, blogs, page sections, Header, Footer, SEO, media, orders, users, roles/permissions, AI, MCP, settings/security, and audit modules. The catalog includes view/create/edit/delete/publish/unpublish/reorder/status/suspension/assignment/configuration operations as applicable. Protected permissions cover user deletion, role administration, permission assignment, AI/MCP credentials and connections, and critical security settings.

`ensure_permission` authenticates the request, loads effective permissions, returns `401` for unauthenticated JSON requests and `403` for authenticated denials, shares presentation-only permission data with MiniJinja, and audits denied/privileged writes. Sidebar links and action buttons use the same effective-permission map for presentation, but the backend middleware and handler checks remain authoritative. User and role handlers additionally prevent self-promotion, unauthorized Super Admin modification, protected-grant escalation, and removal/demotion of the last active Super Admin.

The service exposes reusable `authorize`, `has_permission`, `effective_permissions`, and role/permission assignment interfaces. Future AI instructions and MCP tool calls must pass the authenticated user's effective permissions through this same service; neither AI nor MCP may directly bypass it with database access. The AI agent and MCP server are not implemented in this milestone.

## Security and privacy

- Admin routes require authentication, an active account, and the specific effective permission; new users default to non-administrator.
- Web forms retain CSRF protection, session renewal, validation, and nested old-input preservation.
- Public media is served only when `visibility = 'public'`; private/anonymous requests return `404`. Private downloads and CMS inline previews require the authenticated admin route.
- Public APIs use explicit response contracts, not complete model serialization. Database disk names, storage paths, and secrets are excluded.
- CMS content is validated against registered schemas. Unknown fields, unsafe URL schemes, invalid types, and malformed JSON are rejected. Bare domains are normalized to HTTPS, and section validation errors retain field paths so the editor can highlight the exact input.

## Current status and remaining work

The persistent local CMS, registered Homepage/Inventory/Product details editors, global Header/Footer, dedicated blog module, reusable media-library image picker, Astro SSR integration, and RBAC-backed Users/Roles/Audit screens are implemented and verified at application-test level. The blog migration/seed and normal backend/SSR restart are complete; persistent verification found 73 permissions and three placeholders, and the rendered blog smoke checks passed. Browser-level picker verification remains pending. Product detail pages use the global layout and editable reusable template, and the authenticated CMS Orders screen lists submissions with In process and Completed actions.

Cart/payment checkout, enquiries, public customer registration, full order administration, browser-level CMS testing, durable login throttling, production cache invalidation, production media/proxy checks, and deployment remain pending. The approved RBAC migration/seeder and normal backend/SSR restart are complete. No production deployment, commit, or push has been performed.
