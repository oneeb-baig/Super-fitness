# Super Fitness

A marketplace for new and used commercial gym equipment.

## Approved technology stack

- Public frontend: Astro SSR, TypeScript, Tailwind CSS, minimal vanilla JavaScript
- SSR runtime: official `@astrojs/node` adapter in standalone mode
- Backend: Laravel Rust, Axum, Tokio
- Database: SQLite with WAL mode where appropriate
- CMS: Laravel Rust, MiniJinja, HTMX, native HTML forms, Tailwind CSS
- Deployment target: one Ubuntu VPS with Nginx, systemd, and Cloudflare

## Current implementation status

- Frontend dependencies and the Astro Node standalone SSR foundation are installed and build-checked.
- Phase 1 initial pages are implemented for review: design system, shared header/footer, homepage, and inventory listing with temporary mock data.
- Mock domain contracts and catalog services are separated from visual components in `frontend/src/types`, `frontend/src/data`, and `frontend/src/services`.
- Selected supplied images are copied into `frontend/public/images`; the original `assets/` folder is unchanged.
- Phase 2.1 backend foundation and stabilization are implemented: initial SQLite migrations, typed models/relationships, public-read `/api/v1` catalog/page APIs, secure public/private media routes, and complete API response contracts.
- Phase 2.2 admin/CMS hardening is implemented: administrator authentication/authorization, session renewal and CSRF checks, product/taxonomy/page/settings/media management, MiniJinja templates, and HTMX progressive enhancement. Media deletion and primary-image changes use transactional database safeguards.
- Verification passes: formatting, locked compilation, Clippy with warnings denied, all 30 Rust tests (16 admin, 10 catalog, 4 foundation), Astro TypeScript checks, and the Astro production build. `npm audit` reports zero vulnerabilities.
- Astro still uses temporary mock data. Frontend/API integration, persistent runtime configuration, cache invalidation, cart/orders/enquiries/CSV, and production deployment remain pending.
- No production deployment has been configured.

## Development setup

### Frontend

```text
cd frontend
npm ci
npm run dev
npm run build
npm run check
```

### Backend dependency setup

```text
cd backend
cargo fetch
cargo check --locked
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

The initial migrations are registered in the backend application and run against isolated in-memory SQLite databases during tests. Persistent runtime configuration and a production database have not been configured. Use Cargo commands for backend development; Laravel CLI is not installed.

Public read endpoints are documented in `API_DOCUMENTATION.md`; schema and relationships are documented in `DATABASE.md`.

## Frontend preview routes

- `/` — homepage design preview using temporary mock content.
- `/inventory` — inventory design preview with native GET search, sorting, and mock filters.

## Admin/CMS routes

- `/login` — administrator login; non-administrator accounts are rejected.
- `/admin` — authenticated administrator dashboard.
- `/admin/products`, `/admin/categories`, `/admin/brands`, `/admin/conditions`, `/admin/pages`, `/admin/media`, and `/admin/settings` — existing CMS management screens.

The CMS uses MiniJinja, native HTML forms, and HTMX. Private media downloads require an authenticated administrator; anonymous public media is served only for assets explicitly marked public. Tests use isolated in-memory SQLite databases and fake storage; no persistent database is created by the test suite.

## Environment and secrets

Use environment variables for configuration. Do not commit `.env` files, API keys, passwords, tokens, or production secrets.

## Deployment overview

The approved deployment target is one Ubuntu VPS running Nginx, the Astro Node standalone SSR process, and the compiled Laravel Rust service under systemd. SQLite and uploaded media must use persistent directories outside release directories. Deployment has not been configured yet.
