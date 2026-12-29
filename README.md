# Super Fitness

A custom marketplace and inventory-management application for new, demo, used, and clearance commercial gym equipment.

## Approved technology stack

- Public frontend: Astro 7.5.3 SSR, TypeScript, Tailwind CSS 4, and minimal vanilla JavaScript.
- SSR runtime: official `@astrojs/node` adapter in standalone mode.
- Backend: Laravel Rust 0.5.0, Rust, Axum, and Tokio.
- Database: SQLite with WAL/busy-timeout settings in the local environment.
- CMS: MiniJinja, HTMX, native HTML forms, and Tailwind CSS.
- Deployment target: one Linux VPS with Nginx, systemd, Cloudflare, persistent SQLite, and persistent media storage.

## Current implementation status

- The existing Astro design system, responsive Homepage, Inventory page, reusable components, and supplied WebP assets are preserved.
- Phase 2.1 catalog APIs, filtering, sorting, pagination, disjunctive facets, publication checks, and public/private media protections are implemented and tested.
- Phase 2.2 administrator authentication, authorization, CSRF/session handling, product/taxonomy/settings/media management, and transactional media safeguards are implemented.
- A complete RBAC foundation now provides Super Admin, Admin, Moderator, and Product Manager roles, granular permissions, individual allow/deny overrides, protected Super Admin safeguards, user/role management screens, audit logging, and reusable authorization services for future AI/MCP tools. The AI agent and MCP server themselves are not implemented.
- The CMS now includes the requested sidebar structure: Dashboard, Products, Categories, Brands, Conditions, Pages, Blogs, Header, Footer, Orders, Users, Roles & permissions, Audit log, and Settings. Media remains available as a utility entry, and navigation/actions are filtered by effective permissions.
- Homepage, Inventory, and Product details are registered, section-based CMS pages. The editor supports typed fields, ordered sections, visibility, drafts, publishing, unpublishing, SEO metadata, validation, and nested old-input preservation.
- The Homepage (`/`) includes an accessible admin-login icon. Local development derives the backend login URL from the local API setting; production uses the same-origin `/login` proxy. `PUBLIC_ADMIN_URL` can override the destination explicitly.
- CMS URL fields accept local paths, `tel:`, `mailto:`, and HTTPS URLs. Bare domains such as `mis.technotch.dev` are normalized to `https://mis.technotch.dev`; invalid section fields now show a red border and an inline error message.
- Homepage inventory previews support `limit = 0` for all published products; the current local Homepage is set to `0`. Positive values limit the preview. Quick-filter chips are suggestions, while Clear/Reset filters appears only for active filters and uses normal navigation.
- Global Header and Footer documents are managed through dedicated CMS screens and fetched by Astro on every SSR request. Published changes do not require an Astro rebuild. The Header CMS shows editable Facebook, Instagram, and YouTube preview rows with blank URLs; blank rows are not saved as fake links, and real URLs use the existing published Header integration. Saved social links render the appropriate platform SVG icons, with a text fallback for other platforms.
- CMS image fields include a reusable media-library picker with thumbnails, removal, drag-and-drop upload, CSRF-protected uploads, and visibility handling. Public page/Header/Footer fields accept public media; product/category media-ID fields retain authorized private assets. Astro-owned `/images/...` previews in both the Media index and picker use the optional `FRONTEND_URL`; private previews use the authenticated inline `/admin/media/{id}/preview` route.
- Persistent local SQLite is configured at `backend/storage/app/database.sqlite`. Nine forward migrations have been applied, including the RBAC and blog migrations. The idempotent seeder imports the existing 11 mock products, taxonomy, conditions, page content, Header, Footer, and three empty-body blog placeholders without duplicating records or overwriting later administrator edits. It initializes four protected system roles and 73 permissions, including the six blog permissions. The existing administrator without a role was bootstrapped as Super Admin.
- Astro uses the real backend API through the existing catalog/content service layer. Mock data remains only as a network-failure fallback; valid empty responses, missing pages, and draft/unpublished responses do not fall back to stale mock content.
- Product detail pages and no-payment order requests are implemented, with submissions listed in the authenticated CMS Orders screen. Users now supports role assignment, account status, effective-permission review, and protected administration; no sample payments, customer accounts, cart, or fake checkout behavior were created.

## Blog module

The dedicated blog module is available at `/blogs` and `/blogs/{slug}`, with CMS management at `/admin/blogs`. The three existing homepage cards are retained as published placeholders with empty bodies, so their individual links remain disabled until body content is added. The listing uses the global Header/Footer and does not add another API request to the Homepage. Super Admin and Admin receive full blog permissions; Moderator receives view/create/edit access with publishing requiring a separate grant; Product Manager receives no blog access. Backend middleware enforces every blog route.

## Development setup

### Frontend

```text
cd frontend
npm ci
npm run dev
npm run check
npm run build
npm run preview
```

The local API default is `http://127.0.0.1:8000/api/v1`. Set `PUBLIC_API_URL` to the appropriate public/backend API origin for another environment. Do not put backend secrets in frontend environment variables or browser code.

### Backend

```text
cd backend
cargo fetch
cargo check --locked
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo run --locked -- migrate
cargo run --locked -- db:seed
cargo run --locked -- serve --host 127.0.0.1 --port 8000
```

For separate local Astro and backend servers, set `FRONTEND_URL=http://127.0.0.1:4321` in `backend/.env` (the example file includes it). `frontend/astro.config.mjs` binds the development server to `127.0.0.1`, matching the CMS host so browser image requests are same-site and allowed by Astro 7's development security middleware. This non-secret public origin is used only to preview Astro-owned `/images/...` assets in the Media index and admin picker; `APP_URL` remains the backend origin. Production SSR is unaffected. Tests use isolated in-memory SQLite with one connection and `refresh_database()`. The persistent local database is separate and is not used by the test suite. Laravel CLI is not installed; use the Cargo commands above.

## Public routes

- `/` — SSR Homepage with registered CMS sections and live catalog data.
- `/inventory` — SSR Inventory with server-side filtering, sorting, facets, and pagination.
- `/blogs` and `/blogs/{slug}` — SSR blog listing and content-ready detail pages using the global layout.
- `/api/v1/products`, `/api/v1/products/{slug}`
- `/api/v1/categories`, `/api/v1/brands`, `/api/v1/conditions`
- `/api/v1/pages`, `/api/v1/pages/{slug}`, `/api/v1/pages/home`
- `/api/v1/blogs`, `/api/v1/blogs/{slug}` — published blog placeholders/listing and content-ready detail responses
- `/api/v1/global/{key}`, `/api/v1/header`, `/api/v1/footer`
- `/media/{id}` — only explicitly public media; private/anonymous requests return `404`.

See `API_DOCUMENTATION.md` for contracts and query rules.

## Admin/CMS routes

- `/login` and `/logout` — existing administrator authentication.
- `/admin` — dashboard.
- `/admin/products`, `/admin/categories`, `/admin/brands`, `/admin/conditions` — catalog management.
- `/admin/pages` — registered page and section management, including Homepage, Inventory, and Product details.
- `/admin/blogs` — blog list/create/edit/delete and publication management.
- `/admin/header`, `/admin/footer` — global published content management.
- `/admin/orders` — order review with In process and Completed actions; `/admin/users` — user, role, status, and effective-permission management.
- `/admin/roles` — role and grouped permission management; `/admin/audit` and `/admin/audit/export` — security/administrative audit review and CSV export.
- `/admin/media`, `/admin/settings` — existing media and website settings, with critical-setting redaction/protection.
- `/admin/media/library` and `/admin/media/library/upload` — authenticated JSON library and upload endpoints used by the CMS image picker.
- `/admin/media/{id}/preview` — authenticated inline image preview for private media; it is not a public media route.

All protected admin routes require an authenticated, active user and the specific effective permission for that route. Guests receive the existing login redirect for browser requests (or `401` for JSON), authenticated users without permission receive `403`, and suspended users lose access even with an existing session. New users do not receive administrator privileges by default.

## Registering a future Astro page

Creating an Astro route does not automatically make it CMS-editable. To register a page:

1. Develop the Astro route, layout, and reusable section components.
2. Add a `TemplateDefinition` in `backend/src/cms/registry.rs` with a unique `template_id`, route slug, schema version, supported section definitions, and typed field/repeater schemas.
3. Add the corresponding initial section documents with `initial_sections` when the template needs seed content.
4. Add a frontend renderer for the new section types using `frontend/src/utils/cms.ts` and the existing service/layout patterns. Do not store raw Astro source or arbitrary HTML as page content.
5. Run `cargo run --locked -- db:seed`. The seeder registers only newly added templates and initializes their pages without recreating existing administrator-edited content.
6. Verify the CMS editor and the published-only public API before enabling the new public route.

The registered template and schema are also stored in `page_templates`; ordered typed JSON documents are stored in `page_sections`. `pages.body` is retained only for legacy, non-registered pages.

## Product order requests

Product View controls open SSR `/products/{slug}` detail pages with images, descriptions, specifications, pricing, and availability. The native Order Now form collects name, email, required phone, and optional notes. The phone uses a separate country-code field defaulting to the USA code `+1`; the backend validates and normalizes the complete number before storing it. The form posts through the same-origin Astro `/order-requests` endpoint to `POST /api/v1/orders`. The backend also applies a client throttle and honeypot check and stores transactional product/price snapshots in the existing order tables. No payment or cart behavior is included. Authenticated administrators can review submissions at `/admin/orders` and use **In process** and **Completed** actions to move requests through fulfilment.

The reusable **Product details** template is available under **CMS → Pages → Product details → Edit sections**. Its `product_summary` and `product_information` sections control reusable labels, visibility, and ordering; product names, images, prices, specifications, availability, and order data remain dynamic for each `/products/{slug}` page. Product pages use the main global Header and Footer.

## Verification

The current local verification results are:

- `cargo fmt --check`, `cargo check --locked`, and `cargo clippy --all-targets -- -D warnings` pass.
- `cargo test --locked` passes 65 tests: 18 admin, 5 blog, 10 catalog, 12 CMS, 4 foundation, 5 order-request, and 11 RBAC tests.
- `npm run check` reports zero errors, warnings, and hints across 34 files.
- `npm run build` passes with the Astro Node standalone SSR adapter.
- `npm ls` completes and `npm audit` reports zero vulnerabilities.
- Live SSR smoke checks returned `200` for Homepage and Inventory with the real 11-product database content.
- RBAC and blog persistent migration/seeding completed with four protected roles, 73 permissions, and three empty-body blog placeholders; the existing administrator was bootstrapped as Super Admin. Restarted backend/SSR smoke checks returned `200` for health, blog listing, and product SSR, `401` for guest JSON admin requests, and `302` for browser guests. A second seed preserved the same records and grants.

## Remaining work and constraints

- Server-side cart/payment checkout, payment processing, enquiry forms, CSV import/export, and production deployment remain separate later phases.
- The CMS Orders screen supports review and status actions. Users and role/permission administration are implemented for CMS accounts; public customer account registration is not implemented.
- The registry currently ships Homepage, Inventory, and Product details definitions. Future templates require the explicit backend registry and Astro renderer steps above; routes are not auto-discovered.
- Browser-level CMS and image-picker testing, durable login throttling, production media/proxy verification, cache-invalidation policy, and production security/performance audits remain before production readiness.
- The RBAC and blog migration/seeders and normal backend/SSR restarts have been completed with approval. Browser-level image-picker verification and the separate production performance audit remain pending. No commit, push, production deployment, or Git history change has been performed.

## Documentation

Keep `PROJECT_STATUS.md`, `DEVELOPMENT_LOG.md`, `ARCHITECTURE.md`, `DATABASE.md`, `API_DOCUMENTATION.md`, and `CHANGELOG.md` updated with each milestone. Do not create duplicate documentation files.
