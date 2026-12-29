# Project Status

Last updated: 2026-12-29

## Current phase

The recovered frontend, Phase 2.1 public API, and Phase 2.2 admin/CMS hardening are preserved. The current milestone adds a persistent, registered, section-based CMS, connects the existing Astro SSR frontend to the Laravel Rust backend, provides a reusable CMS media-library image picker, implements product detail pages with an editable Product details template and global Header/Footer, adds no-payment order requests with CMS status actions, and completes the RBAC foundation for four roles, granular permissions, individual overrides, user/role administration, and audit logging. The current milestone also adds a dedicated blog module with CMS management, frontend listing/detail routes, disabled empty-body placeholder links, and granular blog permissions. Cart, payment checkout, enquiries, public customer registration, and production deployment remain separate later phases.

## Completed and verified

- Preserved the existing Git repository, `main` branch, recovered backend work, frontend design, components, assets, and uncommitted work. No commit or push was performed.
- Restored the approved Windows/Node/Rust/MSVC/Git toolchain and verified the existing project without changing dependency manifests or lockfiles.
- Implemented Phase 2.1 catalog reads, filtering, sorting, pagination, disjunctive facets, published-only content, and secure public/private media behavior.
- Completed Phase 2.2 administrator security, CSRF/session handling, product/taxonomy/settings/media management, and transactional media/image cleanup.
- Added forward SQLite migrations for registered templates, ordered page sections, global Header/Footer documents, content-version payloads, roles/permissions foundations, and future order/order-item snapshots.
- Applied eight forward migrations to the local persistent database at `backend/storage/app/database.sqlite`, including the RBAC migration, and ran the idempotent seeder with approval.
- Added an idempotent seeder for the existing 11 products, brands, categories, conditions, Homepage, Inventory, Product details, Header, and Footer. Repeated seeding does not duplicate records or overwrite administrator edits; newly registered templates can be added later without recreating existing content.
- Added the requested CMS sidebar and dedicated Conditions, Header, Footer, Orders, and Users entries while retaining Media.
- Implemented registered page creation/editing, typed section fields, section ordering, visibility, drafts, publishing, unpublishing, SEO fields, validation, and nested old-input preservation.
- Added a homepage-only admin-login icon with local backend and same-origin production URL handling.
- Set the Homepage `inventory_preview.limit` to `0` to show all published products. The count shows shown versus total, quick filters remain suggestions, and reset controls appear only for active filters.
- Normalized bare CMS domains to HTTPS and added field-specific red highlights and inline messages for invalid section URLs.
- Implemented global Header/Footer management with navigation, dropdown links, repeated link groups, ordering, visibility, and publication controls. The Header editor exposes editable Facebook, Instagram, and YouTube preview rows with blank URLs; blank rows are not saved, and real URLs use the existing public Header integration. Saved social links render platform SVG icons with a text fallback for other platforms.
- Added a reusable CMS image picker for page sections, repeated content, Header/Footer logos, product images, and category images. It supports library selection, removal, drag-and-drop upload, CSRF protection, and public/private visibility rules. Astro-owned image previews in the Media index and picker use `FRONTEND_URL`; private previews use an authenticated inline route.
- Connected Astro to the real API through the existing catalog/content service abstraction. Header, Footer, registered page sections, products, categories, brands, conditions, facets, and pagination are fetched during SSR without rebuilding Astro.
- Preserved mock data only as a network-failure fallback. Valid empty responses and draft/unpublished/missing content do not fall back to stale mock content.
- Added RBAC-backed Users and Roles & permissions screens with role badges, account status, effective permissions, individual overrides, protected Super Admin safeguards, and audit/CSV review. No fake customer accounts or payment records were created.
- Added SSR product detail pages, native Order Now forms, validated `POST /api/v1/orders` creation with transactional product/price snapshots, and an authenticated CMS Orders list showing submitted customer and line-item details. Phone is required with a country-code field defaulting to USA `+1`; backend validation normalizes the stored number. Removed static cart preview UI and the Header cart toggle; no payment flow was added.
- Product detail pages now use the main global Header/Footer and the reusable **Product details** CMS template (`product-details`) with editable summary/order and description/specification sections. Live product data remains dynamic for every product slug.
- Added authenticated, CSRF-protected order status actions for **In process** (`processing`) and **Completed** (`completed`), including transition validation.

- Added the dedicated blog module: `/admin/blogs` CMS CRUD and publication controls, `/blogs` and `/blogs/{slug}` Astro routes, global Header/Footer integration, three existing placeholder cards with disabled links, and `blogs.*` permissions. Super Admin/Admin have full access, Moderator has view/create/edit with publishing requiring a grant, and Product Manager is denied.

## Verification results

- `cargo fmt --check`: passed.
- `cargo check --locked`: passed.
- `cargo clippy --all-targets -- -D warnings`: passed.
- `cargo test --locked`: 65 passed, 0 failed (18 admin, 5 blog, 10 catalog, 12 CMS, 4 foundation, 5 order-request, 11 RBAC).
- Approved persistent RBAC and blog migration/seeds and process restarts completed. Read-only SQLite verification found four protected roles, 73 permissions, three empty-body blog placeholders, one Super Admin assignment, and all seed markers. Live checks returned `200` for backend health, blog listing, and product SSR, `401` for guest JSON admin requests, and `302` for browser guests. A repeated seed preserved the same records and grants.
- Admin product-list regression coverage confirms category, brand, and condition names render instead of numeric foreign-key IDs.
- `npm run check`: 34 files, 0 errors, 0 warnings, 0 hints.
- `npm run build`: passed with the Astro Node standalone SSR adapter.
- `npm ls`: passed; `npm audit`: 0 vulnerabilities.
- Live API/SSR smoke checks: 11 products, seven Homepage sections, three Inventory sections, and `200` responses for `/` and `/inventory` with real database content. An isolated production SSR server on port 4323 with temporary SQLite verified the product page, a real `303` success for `+1` / `202 555 0147`, and invalid-phone/email preservation/errors, including rejection of `123456789`. After restarting the normal processes, production SSR port 4322 returned the invalid-phone error with preserved values and backend port 8000 returned `422` validation instead of `404`; no persistent test order was created.
- Isolated production SSR on port 4323 and Chrome verified the product page uses the main global Header/Footer, renders both Product details CMS sections with dynamic product data, and displays correctly at desktop and true 390px mobile widths. Temporary verification processes were stopped.
- Headless Chrome verified the real Astro development WebP loads at `127.0.0.1:4321` with a `320×240` intrinsic size. Full Media-index/picker browser verification remains pending.
- Chrome CSS breakpoint verification confirmed the compact Media grid shows 2/3/4/5 columns at 500/800/1100/1400px with 112px thumbnails.
- Chrome hover verification confirmed every Homepage navbar item, including About and View Invoice, changes to the approved red hover color with reduced motion enabled.
- Preview smoke confirmed one admin-login link on `/` pointing to `http://127.0.0.1:8000/login` locally, and no admin link on `/inventory`.

## Currently implemented but with bounded scope

- Homepage, Inventory, and Product details have registered section editors and Astro renderers. Other future Astro routes require an explicit backend template definition and a corresponding frontend section renderer; routes are not auto-discovered.
- The CMS Orders screen supports review plus In process/Completed actions. CMS Users and role/permission administration are implemented; public customer profiles/registration and full order administration remain later work.
- Page repeater content is editable and global Header/Footer repeaters support add/remove/reorder. The page editor focuses on the registered section set rather than providing a generic visual page builder.
- SSR uses server responses for loading behavior; network failure retains the design preview, while valid API empty/missing responses have explicit empty/unavailable states.

## Pending

- Server-side cart and payment checkout, payment status workflows, enquiry forms/management, and CSV import/export.
- Public customer accounts/registration and full order management screens. Browser-level image-picker verification and production performance measurement also remain pending.
- Browser-level CMS and image-picker smoke testing, durable login throttling, content-version cache-invalidation policy, and production media URL/Nginx verification.
- Functional, responsive, security, performance, SEO, accessibility, and production-readiness testing.
- Production deployment, production migrations, DNS/Cloudflare/Nginx/systemd changes, commits, and pushes remain unauthorized.

## Known constraints

- The local persistent database is gitignored and separate from in-memory tests. Do not delete or overwrite it during recovery or verification.
- Mock fallback data remains for network failures only. The old hardcoded catalog totals are not used for live API counts; counts come from database queries.
- Product View controls now open real SSR detail pages. Email/signup/sell/delivery forms remain explicit previews until their approved backend phases are implemented.
- The two previously noted desktop stock-list asset/layout differences remain design-review items; no unapproved redesign was performed.
- No production deployment or Git history operation has been performed.

## Latest completed milestone

Persistent registered CMS content, global Header/Footer management, Astro/backend integration, reusable media-library picking/uploading, product detail pages with an editable Product details template, no-payment order requests with required phone/country-code validation and CMS status actions, a dedicated blog module, and the complete RBAC foundation. Isolated backend tests cover all four roles, overrides, 401/403 responses, suspended sessions, self-promotion, protected grants, last-Super-Admin protection, audit logging, and existing CMS regressions. The approved RBAC and blog migration/seeds and normal backend/SSR restarts are complete. Read-only SQLite verification found four protected roles, 73 permissions, three empty-body blog placeholders, and the existing administrator assigned to Super Admin; live smoke checks returned `200` for health/template/product SSR and `401` for guest JSON admin/audit requests. Browser-level picker verification and production performance measurement remain pending.

## Next recommended task

Review **CMS → Blogs** and `/blogs` now that the persistent blog migration/seed and normal backend/SSR restart are complete. The existing RBAC screens remain available under **CMS → Users**, **CMS → Roles & permissions**, and **CMS → Audit log**. The public product page remains available at `http://127.0.0.1:4322/products/life-fitness-signature-circuit`. Browser-level image-picker verification and the separate production performance audit remain pending. Do not start cart, payment checkout, production deployment, commit, or push without separate approval.
