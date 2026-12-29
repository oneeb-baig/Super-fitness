# Changelog

## Unreleased

### Blog module and granular blog permissions

- Added a dedicated `blogs` SQLite table and forward migration, typed model/service, published-only public API routes, and CMS list/create/edit/delete/publication screens at `/admin/blogs`.
- Added Astro `/blogs` and `/blogs/{slug}` routes using the existing global Header/Footer. The three existing cards are retained as published placeholders with empty bodies, so their links remain disabled until content is added; the Homepage does not make an additional blog API request.
- Added `blogs.view`, `blogs.create`, `blogs.edit`, `blogs.delete`, `blogs.publish`, and `blogs.unpublish`. Super Admin/Admin receive full access, Moderator receives view/create/edit with publishing requiring a grant, and Product Manager receives no blog access. Backend middleware and sidebar visibility use the same effective permissions.
- Added one-time, idempotent seed markers for blog placeholders, Header navigation, and the RBAC upgrade so later administrator changes are preserved. Verification passed: 65 backend tests, strict formatting/check/Clippy, Astro checks across 34 files, and the production build. The persistent blog migration/seed and normal backend/SSR restart were completed with approval; read-only verification found 73 permissions and three placeholders, and the rendered blog smoke checks passed. No commit, push, or deployment was performed.

### Complete RBAC foundation

- Added four seeded system roles, granular module permissions, individual allow/deny overrides, protected Super Admin safeguards, suspended-account enforcement, and reusable authorization services for future AI/MCP integrations. The AI agent and MCP server are not included.
- Added the forward SQLite RBAC migration for last-login metadata, role/permission protection fields, user overrides, and audit logs. Seeding is idempotent and preserves later administrator changes.
- Added CMS Users, Roles & permissions, and Audit screens with permission-filtered navigation/actions, protected user/role operations, critical-setting redaction, and CSV audit export.
- Verification passed: 60 isolated backend tests, strict formatting/check/Clippy, Astro checks across 31 files with zero diagnostics, and the production build. With approval, the persistent RBAC migration/seed and normal backend/SSR restart were completed; read-only database and live smoke checks passed. No commit, push, or deployment was performed.

### Product details CMS template and order fulfilment actions

- Product detail pages now use the main global Header and Footer rather than compact variants. The reusable **Product details** template is registered in CMS Pages with editable `product_summary` and `product_information` sections; each page still receives live data from its product slug.
- Added the idempotent Product details template/page seed (`product-details`) without a database migration or overwriting administrator edits. The template controls reusable labels, section visibility, and ordering while preserving product-specific content and SEO.
- Added authenticated, CSRF-protected `POST /admin/orders/{id}/status` actions. Administrators can move pending/confirmed requests to **In process** (`processing`) and then **Completed** (`completed`); invalid transitions and invalid statuses are rejected. No payment or refund behavior was added.
- Verification passed: 49 backend tests, strict formatting/check/Clippy, Astro checks across 31 files, and the production build. Isolated production SSR and Chrome checks confirmed the global layout, both template sections, dynamic product content, and desktop/mobile rendering. The normal backend and SSR processes were restarted with these changes; read-only production checks confirmed the template API and global product layout, while a guest status request was rejected with `403` and no order was changed.

### Product details and no-payment order requests

- Added SSR `/products/{slug}` pages with product galleries, descriptions, specifications, availability, pricing, and product-specific SEO metadata. Product View controls now link to these pages.
- Added a native Order Now disclosure and same-origin Astro form endpoint for name, email, required phone, and optional notes. The country-code field defaults to USA `+1`; native constraints check required fields and phone syntax, while backend validation enforces the complete country-specific rules, including USA/Canada 10-digit numbers. Validation errors preserve submitted values and reopen the form; successful submissions show an order reference. Stored phones are normalized without spaces or punctuation. No cart or payment behavior was added.
- Added validated, throttled `POST /api/v1/orders` creation using the existing `orders` and `order_items` tables. Product and price snapshots come from published database rows in a transaction; no migration was required.
- Removed static cart preview markup, styles, types, and the Header CMS cart toggle. The authenticated CMS Orders screen now displays submitted customer details, notes, products, quantities, and totals without payment actions. Removed the order-form statement about no online payment from the public form introduction.
- Verification passed: 48 backend tests, strict formatting/check/Clippy, Astro checks across 31 files, and the production build. Isolated production SSR testing with temporary SQLite verified success and validation-error flows, including valid `+1` / `202 555 0147` submission and rejection of `123456789` with field preservation. The normal backend and production SSR processes on ports 8000 and 4322 were then restarted with the current build; safe invalid-request smoke checks returned validation errors instead of `Not Found`, with preserved form values and no persistent test order. No Lighthouse score was measured.

### CMS media-library image picker

- Added reusable image controls to page sections and repeated content, Header/Footer logos, product images, and category images. Administrators can choose a library thumbnail, remove the current selection, browse for a file, or drag and drop a new image.
- Added authenticated `GET /admin/media/library` and `POST /admin/media/library/upload` JSON endpoints using the existing media storage, validation, sessions, and CSRF middleware. Public page/Header/Footer fields accept only public media; product/category media-ID fields retain authorized private assets.
- Added picker styling and regression coverage for admin-only access, private-media metadata protection, upload responses, and editor markup. No database schema or dependency changes were required.
- Fixed media-library thumbnails for Astro-owned `/images/...` assets using the optional `FRONTEND_URL` setting, and added authenticated inline `/admin/media/{id}/preview` responses for private media. Stored content URLs and public media visibility checks were not changed.
- Updated the Media index to use the same preview URLs as the picker, including private inline previews, and set the local Astro/CMS host consistently to `127.0.0.1` so Astro 7 permits the browser image requests. Added rendered-index regression coverage. Headless Chrome verified the real WebP loads at `320×240`; the full CMS browser test requires a backend restart. Production SSR and performance configuration were not changed.
- Made the admin Media index compact and responsive with up to five cards per desktop row, 112px thumbnails, compact card bodies, and truncated long URLs. Chrome breakpoint checks confirmed 2/3/4/5 columns at 500/800/1100/1400px; all 44 backend tests pass. This is admin-only and does not affect public-site performance.
- Updated the admin product inventory to show category, brand, and condition names instead of numeric IDs, using eager-loaded model relationships without per-product queries. Added regression coverage for the rendered names and removal of the old ID label; all 44 backend tests pass.
- Added editable Facebook, Instagram, and YouTube preview rows to the Header CMS with blank URL fields. Blank rows are not saved as fake links; valid URLs use the existing published Header integration. Regression tests cover preview rendering, blank-row filtering, and valid URL persistence. No database or frontend changes were required.
- Restored Facebook, Instagram, and YouTube SVG icons for saved social links in the Astro Header while preserving their URLs and accessible labels. Added a reusable `SocialIcon.astro` component with a text fallback for other platforms. Live HTML and a Chrome screenshot verified the icons; Astro checks passed across 28 files and the production build passed.
- Fixed Homepage navbar hover colors for both links and pending items, including About and View Invoice. The rule now works with reduced motion enabled without adding fake destinations. Chrome hover verification passed for every navbar item; Astro checks and production build pass.
- Verified formatting, locked compilation, strict Clippy, and 48 Rust tests (18 admin, 10 catalog, 12 CMS, 4 foundation, 4 order-request). Astro checks passed across 31 files with zero diagnostics; production build, `npm ls`, JavaScript syntax checks, and `npm audit` passed with zero vulnerabilities. Browser-level picker testing remains pending. No commit, push, production migration, or deployment was performed.

### Homepage all-product catalog and filter resets

- Added `inventory_preview.limit = 0` support for showing all published products and set the current Homepage to that value with a new content-version record.
- Homepage counts now show shown versus total results.
- Quick-filter chips are clearly suggestions; Clear/Reset controls appear only for active filters and use normal navigation.
- Verified 11 unfiltered products, 7 price-filtered products, and 6 New-filtered products in the live frontend, along with all 42 backend tests and clean frontend checks/build/audit.

### Homepage admin login and CMS URL validation

- Added a homepage-only admin-login icon with local backend and same-origin production URL handling, plus a `PUBLIC_ADMIN_URL` override.
- Bare CMS domains are now normalized to HTTPS; unsafe schemes and malformed authorities remain rejected.
- Section validation now renders field-specific inline errors and red highlights instead of only a generic banner.
- Added regression coverage for both behaviors. Final verification passed 42 Rust tests and all frontend checks/build/audit commands.

### Persistent CMS content and Astro/backend integration

- Added SQLite migrations for registered page templates, ordered typed sections, draft/published states, content-version payloads, global Header/Footer documents, and future role/order structures. Applied seven migrations to the gitignored local persistent database; tests remain isolated in memory.
- Added the reusable page registry, Homepage and Inventory schemas, section-based CMS editing, ordering, visibility, SEO, draft/publish/unpublish workflows, validation, and safe old-input handling.
- Added dedicated Header/Footer management and the requested CMS sidebar. Homepage is under Pages; Orders and Users are read-only foundations without fake functionality.
- Added idempotent seeding for the existing 11 products, categories, brands, conditions, Homepage, Inventory, Header, and Footer without overwriting administrator edits.
- Added published-only public page and global-content APIs, including `/api/v1/pages`, `/api/v1/pages/{slug}`, `/api/v1/pages/home`, `/api/v1/global/{key}`, `/api/v1/header`, and `/api/v1/footer`.
- Connected the existing Astro SSR services to real catalog and CMS content. Mock data is now only a network-failure fallback; valid empty/missing/unpublished responses do not reveal stale mock content.
- Verified all backend commands and 42 Rust tests (16 admin, 10 catalog, 12 CMS, 4 foundation). Astro checks passed across 24 files with zero errors/warnings/hints; production SSR build, `npm ls`, admin JavaScript syntax, and `npm audit` passed with zero vulnerabilities.
- Live SSR smoke checks returned `200` for `/` and `/inventory` with real database content. Browser-level CMS testing, durable login throttling, production cache invalidation, and production media/Nginx verification remain pending. No commit, push, dependency upgrade, production migration, or deployment was performed.

### Phase 2.2 admin/CMS completion

- Secured administrator defaults, login/authorization, session renewal, and CSRF behavior; added admin authentication and failure-path regression tests.
- Added transactional media deletion with reference rechecks and file restoration, transactional primary-image updates, and cleanup-error propagation.
- Added initial condition seeding and database-backed condition-filter validation so CMS-created conditions work publicly.
- Improved product/content validation, Open Graph relationships, private-media defaults, settings old-input isolation, and HTMX navigation/event behavior.
- Verified 30 Rust tests (16 admin, 10 catalog, 4 foundation), Clippy with warnings denied, Astro checks/build, JavaScript syntax, and a zero-vulnerability npm audit. No persistent database, dependency upgrade, commit, or push was performed.

### Phase 2.1 public API stabilization

- Added secure inline public media delivery and authenticated administrative/private downloads with visibility checks and regression tests.
- Expanded catalog regression coverage for filtering, facets, sorting, pagination, invalid queries, published content, and privacy boundaries.
- Added `updatedAt` to product/page API contracts and frontend TypeScript types for full API responses, pagination, and facets.
- Verified 13 Rust tests and frontend TypeScript checks; no persistent database or migration was run.

### R0 Clippy stabilization

- Applied the minimal Clippy-suggested correction in the admin media download handler.
- Verified formatting, locked compilation, Clippy with warnings denied, and all 12 Rust tests.

### Phase 2.1 database and public-read API foundation

- Added create-only SQLite migrations for catalog, media, content, settings, and content-version tables.
- Added typed Laravel Rust models and relationships with integer minor-unit pricing and publication states.
- Added public `/api/v1` product, category, brand, condition, and page read endpoints.
- Added published-only visibility, private-media protection, server-side filtering/sorting/pagination, disjunctive facets, and Call-for-Price behavior.
- Verified with formatting, Clippy with warnings denied, and the complete Rust test suite: 12 tests passed.

### Dependency and toolchain setup

- Installed the approved Astro, TypeScript, Tailwind CSS, HTMX, Node adapter, and Astro checking dependencies.
- Installed Rust/Cargo `1.99.1` and Visual Studio C++ Build Tools.
- Created the approved backend Cargo manifest and fetched backend dependencies.

### Security remediation

- Resolved all six frontend audit findings using verified targeted overrides for `css-select@7.0.0`, `css-what@8.1.0`, and `domutils@4.1.2`.
- Preserved Astro `7.5.3` and `@astrojs/node@11.2.2`.
- `npm audit` now reports zero vulnerabilities.

### Frontend foundation

- Added minimal Astro Node standalone SSR configuration, a base layout, global Tailwind styles, and a temporary build-verification page.
- Production build and Astro/TypeScript checks pass with zero errors and zero warnings.
- Initial Phase 1 pages are implemented for review; remaining pages and backend/database/CMS functionality remain pending.

### Rust quality tools

- Installed and verified `rustfmt` and Clippy with `rustup`; Laravel CLI was not installed.

### Frontend-first initial pages

- Added reusable TypeScript domain contracts, isolated mock data, and a mock catalog service for the approved frontend-first approach.
- Added the design system, shared header/footer, homepage, and inventory page using the supplied assets.
- Added responsive native GET search, sorting, multi-select mock filters, removable filter URLs, and basic SEO metadata.
- Product detail, cart, checkout, remaining public pages, backend integration, and database migrations remain pending review/approval.
