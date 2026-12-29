# Development Log

## 2026-12-29 — Blog module

- Added the forward `2026_01_01_000009_create_blogs_table.rs` migration, `Blog` model, public blog service/API contracts, protected CMS handlers/routes/templates, and dashboard/sidebar entries.
- Added Astro blog listing/detail pages and a blog API adapter. The three existing homepage cards remain as empty-body published placeholders with disabled links; content-ready posts receive detail links. The Homepage makes no additional blog API request.
- Added six granular `blogs.*` permissions and role defaults: Super Admin/Admin full access, Moderator view/create/edit with publishing requiring a grant, Product Manager denied. Added one-time seed markers for placeholders, Header navigation, and RBAC upgrades to preserve administrator changes.
- Verification passed: `cargo fmt --all -- --check`, `cargo check --locked`, strict Clippy, 65 backend tests (including five blog tests), Astro checks across 34 files with zero diagnostics, and the production build. With approval, applied the blog migration/seed and restarted the normal backend/SSR processes. Read-only verification found migration batch 5, 73 permissions, three empty-body placeholders, the expected 6/6/3/0 role grants, and all seed markers; a repeated seed preserved them. Rendered `/blogs`, Homepage, product, and guest CMS smoke checks passed. No commit, push, deployment, or persistent test order was created.

## 2026-12-23 — Dependency and toolchain setup

- Created `frontend/package.json` and installed the approved Astro, Node adapter, TypeScript, Tailwind, HTMX, and Astro checking dependencies.
- Created `backend/Cargo.toml`, fetched backend crates, and generated `backend/Cargo.lock`.
- Added an empty `backend/src/lib.rs` placeholder solely to satisfy Cargo target requirements; it contains no application logic.
- Installed Rust/Cargo `1.99.1` and Visual Studio C++ Build Tools.
- Tests: frontend dependency tree and lockfile checks passed; backend Cargo metadata and crate fetch passed.
- Unresolved: native Rust compilation has not been run.

## 2026-12-23 — Frontend security remediation

- Modified `frontend/package.json` and `frontend/package-lock.json` with tested targeted overrides for `css-select@7.0.0`, `css-what@8.1.0`, and `domutils@4.1.2`.
- Preserved Astro `7.5.3` and `@astrojs/node@11.2.2`; no forced audit fix was used.
- Tests: isolated SVGO optimization, production SSR build, and Astro checks passed; real frontend `npm audit` reports zero vulnerabilities; `npm ls` and lockfile checks passed.
- An initial inline SVGO command had a shell-quoting error and was rerun successfully through the local SVGO CLI.

## 2026-12-23 — Frontend foundation

- Created `frontend/astro.config.mjs`, `frontend/tsconfig.json`, `frontend/src/env.d.ts`, `frontend/src/layouts/Layout.astro`, `frontend/src/pages/index.astro`, and `frontend/src/styles/global.css`.
- Added standard frontend scripts for development, build, checking, and preview.
- Functionality: minimal Astro Node standalone SSR foundation and temporary build-verification page; no final Figma page design is claimed.
- Tests: `npm run build` passed; `npm run check` reported zero errors, zero warnings, and zero hints; `dist/server/entry.mjs` exists.
- Unresolved: final Figma page implementation and backend/database/CMS functionality remain pending.

## 2026-12-23 — Rust quality tools

- Installed the `rustfmt` and `clippy` components with `rustup component add rustfmt clippy`.
- Verified `rustfmt 1.10.0-stable` and `clippy 0.1.99` with `cargo fmt --version` and `cargo clippy --version`.
- Laravel CLI was not installed; backend development will use Cargo commands.

## 2026-12-23 — Frontend-first initial pages

- Changed the implementation order to frontend-first at the user's direction and limited this task to Phase 1 initial pages.
- Created `frontend/src/types/index.ts` with reusable product, category, brand, condition, cart-item, and order contracts.
- Created `frontend/src/data/mockCatalog.ts` and `frontend/src/data/mockContent.ts` for temporary data, kept separate from visual components.
- Created `frontend/src/services/catalog.ts` with a `CatalogService` interface and mock implementation supporting search, multi-select filters, sorting, and call-for-price ordering rules.
- Created `frontend/src/utils/format.ts` for shared currency and condition formatting.
- Copied selected supplied images into `frontend/public/images` without changing the original `assets/` folder.
- Created `frontend/src/components/Header.astro`, `Footer.astro`, `ProductCard.astro`, `CategoryCard.astro`, and `HiddenFilters.astro`.
- Updated `frontend/src/layouts/Layout.astro` and `frontend/src/styles/global.css` with the shared design system, responsive layouts, SEO metadata basics, and supplied branding.
- Replaced `frontend/src/pages/index.astro` with the homepage design composition and created `frontend/src/pages/inventory.astro` with native GET search, sorting, multi-select filters, removable filter URLs, and mock results.
- Product detail, cart, checkout, and remaining public pages were not implemented. Product View controls and email/signup forms are explicitly marked as previews.
- Tests: `npm run check` passed with zero errors, zero warnings, and zero hints; `npm run build` passed; SSR homepage/inventory smoke checks passed; combined filter logic and numeric price-range behavior passed; 14 unique local links passed; all 11 product image endpoints returned `200 image/png`.
- Responsive review: Firefox screenshots captured and inspected at `390px`, `768px`, and `1440px` widths. Final automated scrolling, image-loading, and overflow checks are recorded in the next entry; full Phase 5 performance and accessibility testing remains.
- Unresolved: user review of the initial pages, design approval for remaining pages, backend tests/configuration/migrations, and frontend/backend integration.

## 2026-12-23 — Reference layout refinement and final Phase 1 verification

- Updated `frontend/src/styles/reference.css` to align the supplied mobile/desktop layouts, typography, cards, hero compositing, spacing, motion, and footer variants; fixed narrow-desktop navigation overflow with internal horizontal scrolling.
- Reviewed and retained the existing reusable components and isolated mock-data service layer. No backend, dependency, architecture, or Git history changes were made in this pass.
- Functionality: homepage and inventory reference layouts, responsive product grids, URL-driven multi-select filtering and sorting, removable filters, mobile filter sheet, horizontal sliders, hover transitions, and scroll reveals.
- Tests: `npm run check` passed (19 files, 0 errors, 0 warnings, 0 hints); `npm run build` passed; `npm audit` reported 0 vulnerabilities; `npm ls --depth=0` completed.
- Browser verification: no horizontal overflow or broken images at `390px`, `768px`, `1024px`, and `1440px`; reference heights passed at `390px` and `1440px`; all filter, sort, reset/remove, mobile-filter, and slider assertions passed.
- Unresolved: the desktop stock-list Power Rack image asset and missing sidebar “Talk to Bryce” card remain pending user approval. No commit or push was performed.

## 2026-12-23 — Immediate catalog filtering and frontend optimization

- Added `frontend/src/utils/catalogQuery.ts` and `frontend/src/components/FilterSheet.astro`; updated the header, sidebar, filter form, layout, homepage, inventory page, category card, footer, mock data, and global/reference styles.
- Homepage and stock page now update catalog regions immediately on filter changes with multi-select support, shareable URLs, back/forward handling, and no normal Apply buttons. No-JavaScript fallback forms remain available.
- Added the full home navigation header to the stock page. The homepage displays all 11 current mock products; final curation and pagination remain pending as agreed.
- Generated 26 WebP images and a favicon with the already-installed Sharp dependency, reducing image weight from approximately 4.93 MB to 0.59 MB while preserving original assets. Added hero preload, below-fold lazy loading, ARIA roles, accessible contrast tokens, touch targets, and descriptive link text.
- Tests: `npm run check` passed (21 files, 0 errors, 0 warnings, 0 hints); `npm run build` passed; `npm audit` reported 0 vulnerabilities; `npm ls --depth=0` completed; `git diff --check` passed.
- Browser verification: immediate filter/header assertions passed, including stock quick filters and mobile multi-select. Responsive audits at `390px`, `768px`, `1024px`, and `1440px` found no overflow, broken images, non-WebP images, empty links, generic ARIA labels, or captured page errors; mobile small-target warnings were zero. Back/forward restoration and sampled HTTP `200` responses with correct content types passed.
- Unresolved: a fresh Chrome Lighthouse score has not been measured, production security headers still require approval, and the desktop stock Power Rack asset and missing sidebar “Talk to Bryce” card remain pending. No commit or push was performed in this task.

## 2026-12-24 — Phase 2.1 database and public-read API foundation

- Created `backend/build.rs`, two create-only migrations under `backend/database/migrations/`, `backend/src/models.rs`, `backend/src/contracts.rs`, `backend/src/catalog.rs`, and `backend/tests/catalog.rs`.
- Modified `backend/src/app.rs`, `backend/src/lib.rs`, `backend/src/routes/api.rs`, and `backend/src/testing.rs` to register migrations, expose public routes, and run isolated migrated tests.
- Added catalog/content tables for media, categories, brands, conditions, products, product images, pages, website settings, and content versions. Money uses integer minor units; fixed-price and Call-for-Price states are constrained.
- Implemented published-only product/page reads, public-only media mapping, server-side filtering, OR/AND filter logic, disjunctive facet counts, six sort options, pagination, query validation, and repeated/bracketed query-array support.
- Updated `DATABASE.md`, `API_DOCUMENTATION.md`, `ARCHITECTURE.md`, and `PROJECT_STATUS.md` with the implemented schema, contracts, and status.
- Tests: `cargo fmt --check` passed; `cargo clippy --all-targets -- -D warnings` passed; plain `cargo test` passed with 8 catalog tests and 4 foundation tests, zero failures, and zero doc-tests. An earlier full-suite attempt was interrupted by the app server; the final complete run passed after rebuilding the affected artifacts.
- Unresolved: Astro mock-service integration, admin authentication/CRUD, CMS writes, cache invalidation, cart/orders/enquiries/CSV, persistent environment/storage configuration, server smoke testing, and production deployment remain pending. A later comment-only rebuild was interrupted by app-server restarts and left Cargo artifacts needing regeneration; the comment was reverted, leaving the tested functional source unchanged. No commit or push was performed.

## 2026-12-28 — R0 Clippy stabilization

- Applied the minimal Clippy-suggested correction in `backend/src/admin/media.rs` (`download`).
- Tests: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked` all passed; 12 tests passed (8 catalog and 4 foundation).
- No database, dependency, architecture, or Git history changes were made in this step.

## 2026-12-28 — Phase 2.1 public API stabilization

- Split media delivery into public inline `/media/{id}` responses for explicitly public assets and authenticated `/admin/media/{id}/download` responses for administrative/private assets; anonymous private IDs return `404`.
- Added storage-backed public/private media regression coverage and expanded filter, disjunctive facet, sorting, pagination, invalid-query, published-content, and privacy assertions.
- Exposed existing `updated_at` values as `updatedAt` in product/page API contracts and added frontend TypeScript types for full API products, pages, pagination, and facets without changing UI components.
- Reviewed the existing migrations and models; no persistent schema changes were needed for this milestone. The users `is_admin` default was assigned to the Phase 2.2 security review.
- Tests: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked` passed with 13 tests (9 catalog and 4 foundation). `npm run check` passed with zero errors, warnings, or hints. No persistent database or migration was run.

## 2026-12-28 — Phase 2.2 admin/CMS completion

- Hardened the existing admin implementation without rebuilding it: `is_admin` now defaults to `false`, non-administrator login is rejected, authenticated administrators are redirected away from login, session remember lifetime follows configuration, and the duplicate dashboard route was replaced with a redirect.
- Reviewed and improved product, category, brand, condition, page, settings, and media validation. Product currency codes now require three ASCII letters; product canonical URLs are restricted to HTTP/HTTPS; the Open Graph media relationship was completed.
- Added transactional product-image position/primary updates and media deletion safeguards. Media deletion rechecks product, category, and Open Graph references inside a transaction, uses a same-disk trash move, attempts to restore the file when metadata deletion fails, and surfaces restoration/cleanup failures instead of discarding them.
- Seeded the approved initial conditions (`new`, `demo`, `used`, and `as-is`) and changed public condition-filter validation to use conditions stored in SQLite, so CMS-created conditions work while unknown values still return `400`.
- Fixed admin template/media issues: private uploads default to private, public fallback links use `/media/{id}`, private downloads use the authenticated admin route, and missing storage paths are not rendered as broken image URLs.
- Added HTMX from the existing `htmx.org` dependency and made sidebar/delete-confirmation handlers survive boosted navigation through delegated events. Settings forms now scope flashed old input with `form_id`, preventing one failed update from populating every settings form.
- Added `backend/tests/admin.rs` coverage for authentication, authorization, CSRF, session renewal, validation, media privacy/cleanup, storage failures, referenced media, primary-image rollback, settings old input, and HTMX assets. Added catalog coverage for CMS-created conditions.
- Final tests: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked` passed with 30 tests (16 admin, 10 catalog, 4 foundation). `npm run check`, `npm run build`, both JavaScript syntax checks, `npm ls --depth=0`, and `npm audit --audit-level=high` passed; the audit found zero vulnerabilities.
- No persistent SQLite database or persistent migration was created or run. Dependency manifests and lockfiles were not changed. Remaining work includes frontend/API integration, durable login throttling, content-version cache invalidation, production media URL/proxy verification, browser-level CMS smoke testing, and later cart/orders/enquiries/CSV phases. No commit or push was performed.

## 2026-12-28 — Persistent CMS content and Astro/backend integration

- Added forward migrations for registered page templates, ordered typed page sections, global Header/Footer documents, content-version payloads, roles/permissions foundations, and future order/order-item snapshots. Applied all seven migrations to the gitignored persistent database at `backend/storage/app/database.sqlite`; automated tests continue to use isolated in-memory SQLite.
- Implemented the explicit page registry and reusable typed section schemas for Homepage and Inventory. Added page creation/editing, SEO metadata, section ordering, section visibility, draft/publish/unpublish actions, validation, content-version payloads, and nested old-input preservation. Registered pages use `page_sections.content`; legacy `pages.body` remains only for non-registered pages.
- Added dedicated Header and Footer CMS management with structured navigation, dropdowns, repeated links, ordering, visibility, and publication controls. Added the requested sidebar entries, including Homepage under Pages, plus read-only Orders and Users foundations without fake orders, payments, or customer accounts.
- Added an idempotent content seeder for the existing 11 products, taxonomy, conditions, Homepage, Inventory, Header, and Footer. Repeated seeding does not duplicate records or overwrite administrator edits; later registry additions initialize only newly registered templates.
- Connected the existing Astro SSR service abstraction to published catalog, registered-page, Header, and Footer APIs. Mock data remains only a network-failure fallback; valid empty, missing, and unpublished responses do not expose stale mock content. Header/Footer and page content are fetched during SSR without an Astro rebuild.
- Added CMS regression coverage for registration, page creation/editing, typed validation, ordering, visibility, draft protection, global updates, idempotent seeding, permissions through existing admin middleware, and indexed/nested form old-input handling.
- Final verification: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked` passed with 40 tests (16 admin, 10 catalog, 10 CMS, 4 foundation). `npm run check` passed across 24 files with 0 errors, 0 warnings, and 0 hints; `npm run build`, `npm ls`, `node --check ../backend/public/admin.js`, and `npm audit` passed, with zero vulnerabilities.
- Live API/SSR smoke checks returned `200` for `/` and `/inventory` with 11 real database products, seven Homepage sections, and three Inventory sections. Browser-level CMS smoke testing, durable login throttling, production cache invalidation, and production media/Nginx verification remain pending. No dependency upgrade, commit, push, production migration, or deployment was performed.

## 2026-12-28 — Homepage admin login and CMS URL validation

- Added an accessible admin-login icon only to the Homepage (`/`). Local development derives the backend login URL from the local API origin; non-local deployments use the same-origin `/login` proxy, with `PUBLIC_ADMIN_URL` available as an explicit override.
- Normalized bare CMS domains to HTTPS, so `mis.technotch.dev` is stored as `https://mis.technotch.dev`. Unsafe schemes and malformed authorities remain rejected.
- Added field-path validation errors for section scalar and repeated-item fields. The page editor now displays the general section summary plus an inline message and red border on the exact invalid input.
- Added regression tests for bare-domain normalization and unsafe-URL field highlighting. Final backend verification passed with an isolated Cargo target directory because the existing server held the normal executable: formatting, locked compilation, strict Clippy, and 42 tests (16 admin, 10 catalog, 12 CMS, 4 foundation).
- Frontend verification passed: Astro checks across 24 files with zero errors/warnings/hints, production SSR build, `npm ls`, admin JavaScript syntax, and `npm audit` with zero vulnerabilities.
- Preview smoke returned `200` for `/` and `/inventory`; `/` rendered one admin link to `http://127.0.0.1:8000/login`, while `/inventory` rendered none. The preview process started for this check was stopped; existing backend and Astro processes were left untouched. No commit, push, deployment, or Git history operation was performed.

## 2026-12-29 — Homepage all-product catalog and filter reset fixes

- Added `inventory_preview.limit = 0` support for showing all published products while retaining positive CMS limits for smaller previews. Updated the registry default and Homepage renderer, and made the count show shown versus total.
- Updated the existing Homepage section transactionally from `limit = 4` to `limit = 0`, preserving every other content field and recording content version `11`.
- Clarified quick-filter behavior: price/condition chips with `+` are suggestions, not active filters. Clear/Reset controls are shown only for active filters and use normal navigation instead of the AJAX region updater.
- Verified the live API and rendered pages: Homepage shows `11 of 11` products, the price filter shows `7 of 7`, and the New filter shows `6 of 6`; the unfiltered quick-filter state has no Clear filters button.
- Final verification passed all 42 backend tests, strict Clippy, locked compilation, formatting, Astro checks/build, `npm ls`, admin JavaScript syntax, and `npm audit` with zero vulnerabilities. Existing server processes were left running; no commit, push, deployment, or Git history operation was performed.

## 2026-12-29 — CMS media-library image picker

- Added reusable image controls to registered page sections and repeated content, Header/Footer logos, product images, and category images. The shared dialog supports library thumbnails, selection, removal, file browsing, and drag-and-drop upload without changing the existing CMS design system.
- Added authenticated `GET /admin/media/library` and `POST /admin/media/library/upload` endpoints in `backend/src/admin/media.rs` and `backend/src/routes/web.rs`. Uploads reuse the existing media storage, image validation, session authentication, and CSRF middleware; responses exclude disk names and storage paths.
- Public page/Header/Footer image fields only select public assets and force Public uploads. Product/category media-ID fields retain authorized private assets. Legacy public rows without a stored URL resolve `/media/{id}` against the backend origin rather than Astro.
- Added `backend/public/media-picker.js`, `backend/public/media-picker.css`, and reusable MiniJinja macros in `backend/resources/views/admin/media/field.html`. No database schema or dependency changes were required.
- Backend verification passed: `cargo fmt --check`, `cargo check --locked`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --locked` with 44 tests (18 admin, 10 catalog, 12 CMS, 4 foundation), using the isolated in-memory test configuration.
- Frontend verification passed: `npm run check` across 27 files with zero diagnostics, `npm run build`, `npm ls`, JavaScript syntax checks, and `npm audit` with zero vulnerabilities.
- Browser-level image-picker and drag-and-drop testing remains pending. No persistent migration, commit, push, deployment, dependency upgrade, or Git history operation was performed.

## 2026-12-29 — Media-picker thumbnail correction

- Added the non-secret `FRONTEND_URL` backend setting (default example: `http://127.0.0.1:4321`) so the admin picker can preview Astro-owned `/images/...` assets without changing their stored content URLs or hardcoding a browser port.
- Added authenticated inline `GET /admin/media/{id}/preview` responses for private media thumbnails; the existing `/admin/media/{id}/download` attachment route remains unchanged. Public `/media/{id}` visibility checks are unchanged.
- Updated picker URL handling for backend-relative storage/media paths and corrected the camelCase MIME-type metadata display.
- Regression coverage now checks Astro-owned previews, private inline previews, guest redirects, admin authorization, and storage-metadata protection. All 44 backend tests, formatting, locked compilation, and strict Clippy pass. Browser-level picker and drag-and-drop testing still requires the user after restarting the backend.

## 2026-12-29 — Media grid and local Astro URL correction

- Diagnosed two remaining causes from the screenshots and live probes: the Media index rendered raw `/images/...` paths on the backend origin, and the local Astro development server listens on `::1:4321`, so `FRONTEND_URL=http://127.0.0.1:4321` could not connect.
- During the earlier diagnostic step, verified `http://localhost:4321/images/products/insignia-lying-leg-curl.webp` returns `200`, `image/webp`, and the real 13,460-byte file. No frontend assets were copied into backend storage.
- Updated the Media index to use the same `previewUrl` presentation items as the picker, including authenticated inline previews for private assets, and corrected its camelCase template fields. Stored content URLs and database records were not changed.
- Added rendered Media-index assertions to the existing regression test. Formatting, locked compilation, strict Clippy, and all 44 backend tests pass again. Browser verification still requires restarting the backend and reloading the CMS.

## 2026-12-29 — Same-host Astro image delivery

- Headless Chrome showed that the development server rejects cross-site image subresources with `403 Cross-origin request blocked`; the browser sends `Sec-Fetch-Site: cross-site` but no `Origin` header for these no-CORS image requests, so `security.allowedDomains` cannot authorize them.
- Set `frontend/astro.config.mjs` to `server.host = '127.0.0.1'` and `FRONTEND_URL=http://127.0.0.1:4321`, matching the CMS host. This preserves Astro's security middleware and changes only local development listener configuration; production Node SSR, Nginx, caching, and performance settings are untouched.
- Verified the actual running Astro development server in headless Chrome: `http://127.0.0.1:4321/images/products/insignia-lying-leg-curl.webp` loaded successfully with `naturalWidth=320` and `naturalHeight=240`. The full CMS picker test still requires the backend restart and browser refresh.

## 2026-12-29 — Compact Media library grid

- Updated the admin Media index to a scoped responsive grid with 1, 2, 3, 4, and 5 columns at increasing breakpoints, 7rem thumbnails, compact card bodies, and ellipsized long URLs. The public Astro frontend and production performance configuration were not changed.
- Verified computed Chrome layouts at 500, 800, 1100, and 1400 pixels: 2, 3, 4, and 5 columns respectively, with 112px thumbnail heights. The full backend suite passes again with 44 tests.

## 2026-12-29 — Admin product taxonomy names

- Updated the admin product inventory query to eager-load `category`, `brand`, and `condition` relationships, and changed the list template to display their names instead of numeric foreign-key IDs. This avoids per-product relationship queries and does not change public APIs or database records.
- Extended the existing product regression test to verify `Strength / Technogym` and `Condition Test Condition` render while the old numeric category/brand label is absent. Formatting, locked compilation, strict Clippy, and all 44 backend tests pass.

## 2026-12-29 — Header social preview editing

- Confirmed the stored Header had an empty `social_links` array; the Facebook, Instagram, and YouTube icons are hardcoded preview SVGs, not saved destinations. No real social URLs were invented or recovered from the database.
- The Header CMS now displays editable Facebook, Instagram, and YouTube preview rows with blank URL fields when social visibility is enabled. Existing rows and old validation input are preserved, and the form explains that blank rows are not saved.
- Blank Header social rows are excluded when saving, while valid URLs continue through the existing global-content, public API, and Astro integration. No database migration, schema change, frontend change, or production performance change was made. Regression tests cover the visible preview rows, blank-row filtering, and valid URL persistence; all 44 backend tests pass.

## 2026-12-29 — Social platform icons in saved Header links

- Confirmed saved Facebook, Instagram, and YouTube links were rendering their labels as text because `Header.astro` used the label as the anchor contents. Added `frontend/src/components/SocialIcon.astro` with the existing platform SVGs and a text fallback for unknown platforms, and updated the saved-link renderer without changing any URLs.
- Verified the live development HTML contains all three SVG icons with the original `href` values, and visually checked a Chrome screenshot. `npm run check` passes across 28 files and `npm run build` passes. The separate production SSR process on port 4322 still needs a restart to load the new bundle; no Lighthouse or production performance score was measured.

## 2026-12-29 — Navbar hover feedback

- Moved the Homepage navbar hover-color rule outside the reduced-motion media query and extended it to pending `<span>` items. About and View Invoice remain pending items with no fake destination, while links and pending items now receive the same red hover color.
- Verified actual Chrome hover behavior with reduced motion enabled: every navbar item changed from `rgb(17, 17, 17)` to `rgb(214, 0, 0)`, including About and View Invoice. `npm run check` passes across 28 files and the production build passes. The production SSR process on port 4322 still requires a restart to load the new bundle.

## 2026-12-29 — Product details and no-payment order requests

- Replaced disabled product View controls with SSR `/products/{slug}` pages showing gallery images, description, specifications, price, availability, and SEO metadata. A native `<details>` Order Now control reveals a name/email/phone/notes form without adding a client-side framework or cart script.
- Added `POST /api/v1/orders` with validation, a 10-per-minute client throttle, honeypot protection, published/available-product checks, and transactional database-side product/price snapshots. The existing `orders` and `order_items` tables already contained phone, notes, and snapshot fields, so no migration was run.
- Removed static cart preview markup, styles, cart types, and the Header CMS cart toggle. The authenticated CMS Orders screen now lists submitted customer details, notes, products, quantities, and totals without payment actions.
- Verification passed: `cargo fmt --check`, `cargo check --locked`, strict Clippy, and 47 backend tests; Astro checks passed across 31 files and the production build passed. An isolated production SSR server on port 4323 with a temporary SQLite database verified a real `303` success redirect/order number and invalid-email rendering with preserved values and field errors. Temporary processes were stopped and the normal build was restored. The separate production SSR process on port 4322 still needs a restart; no Lighthouse score was measured.

## 2026-12-29 — Required order phone and validation

- Made phone required and split the form into a country-code input defaulting to USA `+1` and a national-number input. Added native constraints and complete backend validation for required fields, country-code syntax, national-number characters, digit limits, and the USA/Canada 10-digit rule. Removed the “No payment is taken online.” sentence from the public form introduction.
- Normalized accepted phones to `+<country-code><national-digits>` for storage. `phone_country_code` accepts the `country_code` API alias and defaults to `+1` for national-only API requests. No database migration was required.
- Full verification passed: formatting, locked compilation, strict Clippy, and 48 backend tests (18 admin, 10 catalog, 12 CMS, 4 foundation, 4 order-request). Astro checks passed across 31 files with zero diagnostics and the normal production build passed.
- Isolated production SSR testing with temporary SQLite verified a real `303` success for `phone_country_code=+1` and `phone=202 555 0147`, plus rejection of `123456789` with `Enter a valid 10-digit USA/Canada phone number.` and preserved form values. No order was submitted to the persistent database. After approval, the normal backend on port 8000 and production SSR on port 4322 were restarted; safe invalid-request smoke checks confirmed `422` backend validation instead of `404` and a production SSR error redirect with the phone error and preserved values.

## 2026-12-29 — Product details CMS template and order status actions

- Switched product detail pages from compact header/footer variants to the main global Header/Footer. Added the reusable `product_detail` CMS template with `product_summary` and `product_information` sections; live product data remains dynamic for each `/products/{slug}` page.
- Ran the existing idempotent seeder to add the missing `product-details` page and its two sections without a migration or overwriting administrator edits. The template is available under **CMS → Pages → Product details → Edit sections**.
- Added authenticated, CSRF-protected `POST /admin/orders/{id}/status` actions for **In process** (`processing`) and **Completed** (`completed`), with allowed-transition validation and no payment/refund behavior.
- Verification passed: formatting, locked compilation, strict Clippy, and 49 backend tests (18 admin, 10 catalog, 12 CMS, 4 foundation, 5 order-request). Astro checks passed across 31 files with zero diagnostics and the production build passed.
- Isolated production SSR and Chrome verified the global layout, both CMS sections, dynamic product content, and desktop/mobile rendering without horizontal page overflow. Temporary verification processes were stopped. After approval, the normal backend and production SSR processes were restarted; production checks returned `200` for the template API and product page, confirmed the global layout and both CMS sections, and rejected a guest status request with `403` without changing an order.

## 2026-12-29 — Complete RBAC foundation

- Added the forward RBAC migration for `users.last_login_at`, role/permission protection metadata, individual `user_permissions` allow/deny overrides, and non-sensitive `audit_logs`. Reused the existing users, sessions, login, and admin middleware rather than creating another authentication system.
- Seeded Super Admin, Admin, Moderator, and Product Manager with granular module permissions and idempotent defaults. Added effective-permission resolution, protected Super Admin/last-admin safeguards, self-promotion prevention, suspended-session enforcement, and reusable authorization interfaces for future AI/MCP tools. The AI agent and MCP server were not implemented.
- Added CMS Users, Roles & permissions, and Audit screens plus permission-filtered navigation/actions. Protected publication, SEO, media, product-image, Header/Footer, and critical-settings operations in backend handlers as well as routes.
- Verification passed in isolated in-memory SQLite: formatting, locked compilation, strict Clippy, and 60 backend tests (18 admin, 10 catalog, 12 CMS, 4 foundation, 5 order-request, 11 RBAC). Astro checks passed across 31 files with zero diagnostics and the production build passed.
- With approval, applied the RBAC migration and idempotent seed to the persistent database and restarted the normal backend/SSR processes. Read-only verification found four protected roles, 67 permissions, one existing Super Admin assignment, and the seed marker; live health/template/product checks returned `200`, guest JSON admin/audit checks returned `401`, and browser guests received `302`. No persistent test order, commit, push, or deployment was performed.
