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

### Phase 2.1 backend modules

```text
backend/src/models.rs       Typed database models and relationships
backend/src/catalog.rs      Published-only queries, filters, facets, sorting, pagination
backend/src/contracts.rs    Public camelCase API response contracts
backend/src/routes/api.rs   Public /api/v1 routes
backend/database/migrations Create-only initial SQLite schema
```

Astro will call the public API server-side during Phase 3. The current mock service is not connected to these endpoints yet.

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

Phase 2.1 backend foundation is implemented: create-only SQLite migrations, typed catalog/content models and relationships, and public-read `/api/v1` endpoints. The backend exposes published products/pages and public media contracts only. Filtering, server-side pagination/sorting, disjunctive facet counts, and Call-for-Price rules are implemented in `backend/src/catalog.rs`; public response contracts are in `backend/src/contracts.rs`.

The Astro frontend still uses its separate mock catalog service. Phase 3 will replace that temporary source with server-side Laravel Rust API requests without requiring component rewrites.

### Phase 2.2 admin/CMS modules

```text
backend/src/admin/          Authentication, authorization, and CMS handlers
backend/src/routes/web.rs  Admin, login/logout, and media routes
backend/resources/views/   MiniJinja admin templates
backend/public/admin.js    Delegated sidebar and confirmation behavior
backend/tests/admin.rs     Admin security and failure-path regression tests
```

The CMS uses MiniJinja templates, native HTML forms, HTMX progressive enhancement, and Tailwind CSS. New users are not administrators by default. Admin routes require both authentication and an explicit administrator role; state-changing web requests retain CSRF protection.

Public media is served inline only when `visibility = 'public'`; private media requires the authenticated `/admin/media/{id}/download` route. Media deletion rechecks all references in a database transaction and uses a same-disk trash move with attempted restoration on database failure. Primary-image position changes are also transactional. Restoration and filesystem cleanup errors are surfaced rather than hidden; a distributed filesystem/database atomic commit is not claimed.

The initial conditions are seeded in SQLite, and public condition filters validate against the conditions table so CMS-created values work. Frontend API types accept database-managed condition slugs while the initial mock UI retains its existing design and components.

Final verification passes formatting, locked compilation, Clippy with warnings denied, all 30 Rust tests, Astro checks/build, JavaScript syntax checks, and the npm audit. Cache invalidation, durable login throttling, persistent runtime configuration, production media URL/proxy verification, and deployment configuration remain pending.

## Deployment

The planned deployment is one coordinated release on one Ubuntu VPS using Nginx, Node standalone SSR, and a compiled Laravel Rust systemd service. No production deployment has been configured.
