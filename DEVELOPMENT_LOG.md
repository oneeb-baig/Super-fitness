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
