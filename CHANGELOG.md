# Changelog

## Unreleased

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
