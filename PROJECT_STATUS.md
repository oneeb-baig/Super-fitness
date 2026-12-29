# Project Status

Last updated: 2026-12-28

## Current phase

The recovered frontend, Phase 2.1 public API, and Phase 2.2 admin/CMS hardening are preserved. The current milestone adds a persistent, registered, section-based CMS and connects the existing Astro SSR frontend to the Laravel Rust backend. Cart, checkout, payment processing, enquiries, CSV, and production deployment remain separate later phases.

## Completed and verified

- Preserved the existing Git repository, `main` branch, recovered backend work, frontend design, components, assets, and uncommitted work. No commit or push was performed.
- Restored the approved Windows/Node/Rust/MSVC/Git toolchain and verified the existing project without changing dependency manifests or lockfiles.
- Implemented Phase 2.1 catalog reads, filtering, sorting, pagination, disjunctive facets, published-only content, and secure public/private media behavior.
- Completed Phase 2.2 administrator security, CSRF/session handling, product/taxonomy/settings/media management, and transactional media/image cleanup.
- Added forward SQLite migrations for registered templates, ordered page sections, global Header/Footer documents, content-version payloads, roles/permissions foundations, and future order/order-item snapshots.
- Applied seven migrations to the local persistent database at `backend/storage/app/database.sqlite`.
- Added an idempotent seeder for the existing 11 products, brands, categories, conditions, Homepage, Inventory, Header, and Footer. Repeated seeding does not duplicate records or overwrite administrator edits; newly registered templates can be added later without recreating existing content.
- Added the requested CMS sidebar and dedicated Conditions, Header, Footer, Orders, and Users entries while retaining Media.
- Implemented registered page creation/editing, typed section fields, section ordering, visibility, drafts, publishing, unpublishing, SEO fields, validation, and nested old-input preservation.
- Added a homepage-only admin-login icon with local backend and same-origin production URL handling.
- Set the Homepage `inventory_preview.limit` to `0` to show all published products. The count shows shown versus total, quick filters remain suggestions, and reset controls appear only for active filters.
- Normalized bare CMS domains to HTTPS and added field-specific red highlights and inline messages for invalid section URLs.
- Implemented global Header/Footer management with navigation, dropdown links, repeated link groups, ordering, visibility, and publication controls.
- Connected Astro to the real API through the existing catalog/content service abstraction. Header, Footer, registered page sections, products, categories, brands, conditions, facets, and pagination are fetched during SSR without rebuilding Astro.
- Preserved mock data only as a network-failure fallback. Valid empty responses and draft/unpublished/missing content do not fall back to stale mock content.
- Added read-only Orders and Users foundations with future database structures; no fake orders, payments, or customer functionality was created.

## Verification results

- `cargo fmt --check`: passed.
- `cargo check --locked`: passed.
- `cargo clippy --all-targets -- -D warnings`: passed.
- `cargo test --locked`: 42 passed, 0 failed (16 admin, 10 catalog, 12 CMS, 4 foundation).
- `npm run check`: 24 files, 0 errors, 0 warnings, 0 hints.
- `npm run build`: passed with the Astro Node standalone SSR adapter.
- `npm ls`: passed; `npm audit`: 0 vulnerabilities.
- Live API/SSR smoke checks: 11 products, seven Homepage sections, three Inventory sections, and `200` responses for `/` and `/inventory` with real database content.
- Preview smoke confirmed one admin-login link on `/` pointing to `http://127.0.0.1:8000/login` locally, and no admin link on `/inventory`.

## Currently implemented but with bounded scope

- Homepage and Inventory have registered section editors and Astro renderers. Other future Astro routes require an explicit backend template definition and a corresponding frontend section renderer; routes are not auto-discovered.
- Orders and Users are read-only foundations. Full order management, customer profiles, roles/permission administration, and customer authentication are later work.
- Page repeater content is editable and global Header/Footer repeaters support add/remove/reorder. The page editor focuses on the registered section set rather than providing a generic visual page builder.
- SSR uses server responses for loading behavior; network failure retains the design preview, while valid API empty/missing responses have explicit empty/unavailable states.

## Pending

- Product detail pages, server-side cart and checkout, order requests and snapshots in the UI, payment status workflows, enquiry forms/management, and CSV import/export.
- Full Users administration, customer accounts, role/permission management, and order management screens.
- Browser-level CMS smoke testing, durable login throttling, content-version cache-invalidation policy, and production media URL/Nginx verification.
- Functional, responsive, security, performance, SEO, accessibility, and production-readiness testing.
- Production deployment, production migrations, DNS/Cloudflare/Nginx/systemd changes, commits, and pushes remain unauthorized.

## Known constraints

- The local persistent database is gitignored and separate from in-memory tests. Do not delete or overwrite it during recovery or verification.
- Mock fallback data remains for network failures only. The old hardcoded catalog totals are not used for live API counts; counts come from database queries.
- Product View controls and email/signup/sell/delivery forms remain explicit previews until their approved backend phases are implemented.
- The two previously noted desktop stock-list asset/layout differences remain design-review items; no unapproved redesign was performed.
- No production deployment or Git history operation has been performed.

## Latest completed milestone

Persistent registered CMS content, global Header/Footer management, Astro/backend integration, future module foundations, and 42 passing Rust tests with clean frontend checks/build/audit.

## Next recommended task

Review this milestone and approve the next bounded scope. The safest candidates are browser-level CMS verification and the approved product-detail/cart phase; do not start cart, checkout, production deployment, commit, or push without separate approval.
