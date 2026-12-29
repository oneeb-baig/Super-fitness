# Development Log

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
