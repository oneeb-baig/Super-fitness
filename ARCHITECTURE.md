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

- One GitHub repository and one Ubuntu VPS.
- Astro is the complete public frontend and uses SSR as its primary rendering strategy.
- Laravel Rust is authoritative for inventory, CMS content, authentication, orders, and APIs.
- systemd will manage the Astro Node process and Laravel Rust process.
- SQLite and uploaded media will use persistent storage outside release directories.

## Frontend/backend communication

Astro will make server-side API requests to Laravel Rust. Browser requests will use same-origin endpoints through Nginx. Backend credentials and private API secrets will not be exposed to browser JavaScript.

## Publishing and caching

CMS publishing will update SQLite and the public API without rebuilding or redeploying Astro. Draft and unpublished content will never be exposed publicly. Dynamic product, cart, checkout, and unpublished content will not be aggressively cached. Content-version invalidation will cover affected pages and listings, with special freshness requirements for prices and stock availability.

## Current status

The Astro SSR foundation and Phase 1 initial public pages exist: design system, shared header/footer, homepage, and inventory listing. The frontend uses a separate mock catalog service and reusable TypeScript domain contracts; this is temporary data, not a fake backend or live CMS data.

### Current catalog filtering behavior

- Homepage and inventory filter state is parsed by `frontend/src/utils/catalogQuery.ts` using the same category, brand, condition, price, search, and sort rules.
- With JavaScript enabled, filter changes fetch the same Astro route and replace only the catalog regions. The History API keeps URLs shareable and supports back/forward navigation without leaving the current page.
- The normal interface has no Apply button. No-JavaScript fallback forms submit to the same route and remain available through `noscript` controls.
- The stock page uses the same home navigation header as the homepage. The homepage currently displays all 11 temporary mock products; curation and pagination are intentionally deferred.
- WebP assets are served from `frontend/public/images`; original PNG assets are retained. The homepage preloads its hero WebP and below-fold images use lazy loading.

Backend bootstrap exists and `cargo check` passes. Backend application logic, database migrations, CMS routes, caching, and deployment configuration are not implemented yet. Phase 3 will replace the mock service with server-side Laravel Rust API requests without requiring component rewrites.

## Deployment

The planned deployment is one coordinated release on one Ubuntu VPS using Nginx, Node standalone SSR, and a compiled Laravel Rust systemd service. No production deployment has been configured.
