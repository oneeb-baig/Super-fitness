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
- Backend dependency manifest and bootstrap exist, and `cargo check` passes. Backend tests, runtime configuration, database migrations, CMS, and API integration remain pending.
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
cargo check
```

Backend runtime configuration and database migrations are still pending. Use Cargo commands for backend development; Laravel CLI is not installed.

## Frontend preview routes

- `/` — homepage design preview using temporary mock content.
- `/inventory` — inventory design preview with native GET search, sorting, and mock filters.

## Environment and secrets

Use environment variables for configuration. Do not commit `.env` files, API keys, passwords, tokens, or production secrets.

## Deployment overview

The approved deployment target is one Ubuntu VPS running Nginx, the Astro Node standalone SSR process, and the compiled Laravel Rust service under systemd. SQLite and uploaded media must use persistent directories outside release directories. Deployment has not been configured yet.
