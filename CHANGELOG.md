# Changelog

## Unreleased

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
