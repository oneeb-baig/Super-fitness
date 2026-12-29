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
- Laravel Rust owns the database, business logic, APIs, validation, sessions, CMS operations, and future cart/checkout/order functionality.
- SQLite and uploaded media use persistent storage outside release directories.
- systemd will manage the Astro Node and Laravel Rust processes in production.

## Frontend/backend communication

Astro makes server-side requests to the public Laravel Rust API. Browser catalog updates use the same Astro routes and replace only catalog regions. Backend credentials, session secrets, database paths, and private media paths are never exposed to browser JavaScript.

The local default API origin is `http://127.0.0.1:8000/api/v1`; `PUBLIC_API_URL` configures another environment. Production same-origin proxying and media URL behavior must be verified before deployment.

The Homepage admin-login icon uses `PUBLIC_ADMIN_URL` when explicitly configured. Otherwise, a local API origin derives the corresponding backend `/login` URL, while a non-local deployment uses the same-origin `/login` proxy. No backend credentials or secrets are placed in frontend code.

### Current modules

```text
backend/src/models.rs          Typed database models and relationships
backend/src/catalog.rs         Published catalog queries, filters, facets, sorting, pagination
backend/src/cms/registry.rs    Registered page templates and typed section/global schemas
backend/src/cms/documents.rs   CMS JSON validation and form/old-input conversion
backend/src/cms/api.rs         Published-only page/global API projections
backend/src/contracts.rs       Public API response contracts
backend/src/routes/api.rs      Public /api/v1 routes
backend/src/admin/             Authentication and CMS handlers
backend/resources/views/       MiniJinja admin templates
backend/public/admin.js        Delegated sidebar, confirmation, and repeater behavior
backend/database/migrations/   Forward-only SQLite migrations
backend/database/seeders/      Idempotent catalog/content import
frontend/src/services/         Catalog and CMS API adapters with network-only fallback
frontend/src/utils/cms.ts      Typed CMS content helpers
frontend/src/layouts/          Global Header/Footer SSR loading
frontend/src/components/       Existing public design components
```

## Registered pages and content schemas

A registered template has a unique `template_id`, name, route slug, schema version, supported section types, and JSON content schema. `page_templates` stores the registration; `pages` stores page metadata/publication state; `page_sections` stores ordered, enabled/disabled typed JSON section documents.

The initial registry contains:

- `home` for the Astro `/` Homepage, with hero, quick actions, inventory preview, categories, fresh arrivals, services, and photos sections.
- `inventory` for `/inventory`, with inventory heading, catalog controls, and product results sections.

`pages.body` remains only for legacy, non-registered pages. Registered pages use `page_sections.content` as their canonical content and do not duplicate it in `body`.

For the Homepage `inventory_preview` section, `content.limit = 0` means all published products; a positive number limits the preview. The current local Homepage uses `0`. Quick-filter chips are suggestions rather than active filters, and reset links use normal navigation so they cannot be left in a stale AJAX filter state.

Future page registration is explicit, not automatic route discovery:

1. Develop the Astro route and reusable section components.
2. Add a backend `TemplateDefinition` and typed section/field schemas in `backend/src/cms/registry.rs`.
3. Add initial section documents if needed.
4. Add the corresponding Astro renderer using the existing CMS helpers/service layer.
5. Run the idempotent seeder and verify CMS editing plus published-only API behavior.

Do not store arbitrary HTML or raw Astro source as the main content mechanism. MiniJinja and Astro escape CMS values; no `|safe` rendering is used for untrusted content.

## Global Header and Footer

`global_content` stores singleton Header/Footer JSON documents with `draft`, `published`, and `unpublished` states and schema versions. Dedicated admin screens manage logos, display settings, navigation, dropdown links, CTA, contact information, repeated link groups, legal links, and visibility.

Astro's layout fetches both documents on every SSR request with `cache: no-store`. Publishing therefore changes subsequent public responses without rebuilding or redeploying Astro. Draft/unpublished documents are not returned by public APIs. A valid `404` is treated as unpublished/missing content, not as permission to show stale mock content; only a network failure uses the design-preview fallback.

## Publishing and caching

CMS writes occur in database transactions and add payloads to `content_versions`. Public page/global queries filter on `status = 'published'`; public section queries also exclude disabled sections. Dynamic product, cart, checkout, and unpublished content must not be aggressively cached. A production cache-invalidation policy for affected pages/listings, prices, and stock remains to be implemented and verified.

## Catalog behavior

- Filtering, pagination, sorting, and facet counts are server-side.
- Selections within a filter group use OR; different groups use AND.
- Facet counts use disjunctive filtering and retain selected zero-count options.
- Approved sorting includes featured, newest, price ascending/descending, and name ascending/descending. Call-for-Price products follow numeric prices in price sorting and are excluded from numeric ranges.
- Astro consumes the existing `CatalogService` abstraction through an API adapter. Mock data is used only when the backend is unreachable; valid empty responses and API errors are not silently replaced with mock data.

## Security and privacy

- Admin routes require authentication and `users.is_admin = true`; new users default to non-administrator.
- Web forms retain CSRF protection, session renewal, validation, and nested old-input preservation.
- Public media is served only when `visibility = 'public'`; private/anonymous requests return `404`. Private downloads require the authenticated admin route.
- Public APIs use explicit response contracts, not complete model serialization. Database disk names, storage paths, and secrets are excluded.
- CMS content is validated against registered schemas. Unknown fields, unsafe URL schemes, invalid types, and malformed JSON are rejected. Bare domains are normalized to HTTPS, and section validation errors retain field paths so the editor can highlight the exact input.

## Current status and remaining work

The persistent local CMS, registered Homepage/Inventory editors, global Header/Footer, and Astro SSR integration are implemented and verified at application-test and live-smoke-test level. Orders and Users are read-only foundations only.

Product detail, cart/checkout/payment, enquiries, CSV, full customer/order administration, browser-level CMS testing, durable login throttling, production cache invalidation, production media/proxy checks, and deployment remain pending. No production deployment, commit, or push has been performed.
