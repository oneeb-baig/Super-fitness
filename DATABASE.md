# Database

## Status and location

The local persistent SQLite database is:

```text
D:\Oneeb\Super Fitness\backend\storage\app\database.sqlite
```

It is configured through the gitignored `backend/.env` using `DB_CONNECTION=sqlite` and a SQLite URL with `mode=rwc`, WAL, normal synchronous mode, and a busy timeout. The file is separate from test databases and is gitignored. Nine forward migrations have been applied, including `2026_01_01_000008_rbac.rs` and `2026_01_01_000009_create_blogs_table.rs`; the RBAC and blog migrations and idempotent seeds passed on the persistent database with approval. Tests continue to use `sqlite::memory:`, one connection, and `refresh_database()`; they do not create or migrate the persistent file.

SQLite is authoritative for inventory, CMS content, sessions, authentication, and future orders. Monetary values use integer minor currency units.

## Migrations

- `2026_01_01_000000_create_catalog_tables.rs` — media, categories, brands, conditions, products, and product images; initial conditions.
- `2026_01_01_000001_create_content_tables.rs` — legacy `pages`, `website_settings`, and `content_versions`.
- `2026_01_01_000002_create_users_table.rs` — users with `is_admin` default `false`.
- `2026_01_01_000003_create_sessions_table.rs` — framework session table.
- `2026_01_01_000004_create_cms_content_tables.rs` — registered templates, ordered page sections, global content, page metadata, and version payloads.
- `2026_01_01_000005_create_future_modules_tables.rs` — user role/account fields, roles/permissions join tables, orders, and order items. No records are seeded into these future-module tables.
- `2026_01_01_000006_normalize_seeded_cms_content.rs` — guarded replacement of display-only mock totals in untouched seed rows.
- `2026_01_01_000007_normalize_seeded_global_defaults.rs` — guarded preservation of the original disabled Subscribe/social preview defaults in untouched Header seed data.
- `2026_01_01_000008_rbac.rs` — adds `users.last_login_at`, role/permission protection metadata, `user_permissions` allow/deny overrides, and `audit_logs`. The actor foreign key explicitly references `users`.
- `2026_01_01_000009_create_blogs_table.rs` — adds the dedicated `blogs` table, publication states, optional public-media reference, and timestamps. Applied to the persistent database in batch 5.

Applied migrations must not be edited or renamed. New schema changes require new forward migration files.

## Catalog tables

### `media_assets`

Stores `id`, `disk`, unique `path`, `visibility`, `mime_type`, nullable `public_url`, `size_bytes`, and timestamps. Public API queries include only `visibility = 'public'`. Disk and path are internal and excluded from public contracts. Private assets require the local disk and no public URL. Administrative deletion checks references and uses transactional/file-restoration safeguards. The CMS image picker reads and writes this existing table through authenticated endpoints; it requires no schema change.

### `categories`, `brands`, and `conditions`

- Categories store `name`, unique `slug`, optional `subtitle`, optional `image_media_id`, and timestamps. Listing counts are derived from published products, not copied from mock totals.
- Brands store `name`, unique `slug`, and timestamps.
- Conditions store `name`, unique `slug`, `sort_order`, and timestamps. Initial values are `new`, `demo`, `used`, and `as-is`; additional CMS-created conditions are valid public filters.

### `products`

Stores SKU, unique slug, name, optional descriptions, category/brand/condition foreign keys, nullable `price_minor`, currency, price type, stock quantity/status, availability, featured state, JSON specifications, SEO/Open Graph fields, optional Open Graph media, publication state/timestamp, and timestamps.

Checks require fixed-price products to have a numeric non-negative `price_minor` and Call-for-Price products to have a null price. Public product responses expose both major-unit `price` and exact `priceMinor`.

### `product_images`

Stores product/media foreign keys, non-negative unique position within a product, primary-image flag, alt text, and timestamps. Public image queries exclude private media. Position and primary-image updates are transactional.

## CMS content tables

### `pages`

Contains `id`, `title`, unique `slug`, nullable legacy `body`, `status`, SEO title/description, `template_id`, `schema_version`, `published_at`, and timestamps. Status is `draft`, `published`, or `unpublished`.

Registered pages use `page_sections` as their canonical content. `body` is retained only for backward compatibility with legacy non-registered pages.

### `page_templates`

Stores `template_id` (unique), `name`, route `slug` (unique), JSON `supported_section_types`, JSON `content_schema`, `schema_version`, `status` (`active` or `disabled`), and timestamps. The initial registry contains `home` and `inventory`.

### `page_sections`

Stores `id`, `page_id`, `section_key`, `section_type`, non-negative `position`, `enabled`, JSON `content`, and timestamps. `(page_id, section_key)` is unique and `(page_id, position)` is indexed. Public API projections exclude disabled sections and order the remaining sections by position.

Section content is validated against the registered field/repeater schema. It is not arbitrary HTML or raw Astro source.

### `global_content`

Stores singleton `content_key` (`header` or `footer`), JSON `document`, `status`, `schema_version`, `published_at`, and timestamps. Public APIs return only published documents. Header/Footer forms manage structured fields and repeated link groups rather than double-encoding nested JSON into `website_settings`.

### `blogs`

Stores `id`, `title`, unique `slug`, optional `eyebrow`, `excerpt`, `body`, optional `image_media_id`, `image_alt`, `status`, `published_at`, and timestamps. Status is `draft`, `published`, or `unpublished`. The three existing homepage cards are seeded once as published placeholders with empty bodies; their listing cards remain visible but their detail links stay disabled until body content is added. Private media is never exposed by the public blog API.

### `website_settings`

Retains the existing simple key/value settings model: unique `setting_key`, JSON `setting_value`, and timestamps. It is not used for nested global Header/Footer documents.

### `content_versions`

Stores `id`, `content_type`, string `content_id`, positive `version`, nullable JSON `payload`, and `created_at`. Page and global-content updates write payload snapshots for future cache invalidation and audit work.

## Authentication and future module foundations

### `users`, `sessions`, and roles

Users retain `is_admin` default `false` and also have `role` (default `customer`), `account_status` (default `active`), and nullable `last_login_at`. Existing login/logout/session infrastructure is reused; `is_admin` is retained for backward-compatible bootstrap, not as the sole authorization check.

`roles`, `permissions`, `role_permissions`, and `user_roles` now contain the four seeded system roles and the granular permission catalog. `roles.is_system` and `roles.is_protected` distinguish protected system roles from custom roles; `permissions.module` and `permissions.is_protected` identify module groupings and security-sensitive grants. `user_permissions` stores one `allow` or `deny` effect per user/permission pair, with explicit deny taking precedence over role grants. `audit_logs` stores actor/target IDs, action, controlled metadata, success, and timestamp; passwords, hashes, tokens, API keys, and request bodies are never written to it.

The idempotent RBAC seeder inserts missing catalog records and applies default grants only on its first run. Existing administrators without explicit roles are bootstrapped as Super Admin once to preserve access during migration. Later seed runs do not remove administrator role changes or overwrite custom assignments. Suspended users resolve to no effective permissions, including when an existing session is reused.

### `orders` and `order_items`

`orders` provides customer/contact snapshots, fulfilment and shipping fields, notes, order/payment statuses, integer minor-unit subtotal/shipping/tax/total, currency, and timestamps. `order_items` provides order/product references plus historical SKU, product name, unit price, quantity, and line-total snapshots.

These tables contain no fake orders, payment records, or customer accounts. Product order requests now use the existing `orders` and `order_items` tables transactionally, including required customer contact details and historical product/price snapshots. New order requests require a phone, stored as a normalized `+<country-code><national-digits>` value; the frontend country-code field defaults to `+1`. Notes remain optional. No schema migration was required. Authenticated administrators can move requests from `pending_review` or `confirmed` to `processing` (shown as **In process**) and then to `completed` through the CSRF-protected admin status route; invalid transitions are rejected. Cart, payment checkout, and full order management remain later phases.

## Seeding and idempotency

`backend/database/seeders/content.rs` imports the existing 11 mock products, nine brands, eight categories, four conditions, Homepage, Inventory, Product details, Header, and Footer. Existing `/images/...` references are preserved. Missing required mock fields receive deterministic values; public counts are derived from database records rather than copied from hardcoded totals.

The initial import runs transactionally and writes a `cms_seed_version` marker. Later runs only register newly added templates and initialize their pages; they do not recreate existing sections or overwrite administrator edits. Running the seeder repeatedly does not create duplicates.

The same content seeder invokes `rbac::seed_defaults()`. Its separate `rbac_seed_version` marker makes role/permission initialization idempotent and preserves subsequent administrator changes. Blog placeholders use the one-time `blog_seed_version` marker, and the Header Blogs link uses `blog_navigation_seed_version`, so deleting a placeholder or removing that link is not undone by later seeds. The blog RBAC upgrade has its own `rbac_blog_seed_version` marker: it adds only the six new default grants once and does not restore later customized revocations. The code catalog and persistent database now contain 73 permissions, and the blog, Header-navigation, and blog-RBAC seed markers are present. A repeated persistent seed preserved the same three blog records and role grants.

## Publication and privacy rules

- Public product, page, blog, and global-content queries require `status = 'published'`. Blog detail responses additionally require non-empty body content; listing placeholders can remain visible with disabled links.
- Draft/unpublished records and disabled sections are not exposed publicly.
- Private media is excluded by database joins and by the media-serving route; anonymous private requests return `404`.
- Astro-owned `/images/...` references remain stored as frontend-relative URLs. `FRONTEND_URL` affects only admin Media-index and picker preview presentation and does not rewrite database content.
- Public responses use explicit contracts and never expose disk names, storage paths, session secrets, or administrative data.

## Verification

The current suite passes formatting, locked compilation, strict Clippy, and 65 Rust tests (18 admin, 5 blog, 10 catalog, 12 CMS, 4 foundation, 5 order-request, and 11 RBAC). Blog tests cover CRUD/publication permissions, all four roles, sidebar visibility, published-only API reads, private media, empty-body detail protection, idempotent seeding, and customized-grant preservation. CMS tests cover registration, creation/editing, typed schemas, ordering, visibility, draft protection, global updates, idempotent seeding, permissions through existing admin middleware, nested old-input preservation, and media-picker access, upload, Astro-preview, and authenticated private-preview behavior. Order tests cover snapshots, CMS rendering and status actions, CSRF and transition validation, required-phone and country-code validation, phone normalization, draft/unavailable rejection, honeypot input, and call-for-price requests. The approved persistent RBAC and blog migrations/seeds are applied: four protected system roles, 73 permissions, three empty-body blog placeholders, one existing administrator assigned to Super Admin, and all seed markers are present. Restarted backend/SSR smoke checks returned `200` for health, blog listing, and product SSR, `401` for guest JSON admin requests, and `302` for browser guests; empty blog detail returned `404`. A second seed preserved the same records and grants. See `PROJECT_STATUS.md` and `DEVELOPMENT_LOG.md` for command results and remaining work.
