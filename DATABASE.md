# Database

## Status

Phase 2.1 and the Phase 2.2 admin/CMS schema review implement the initial SQLite schema and create-only migrations. The migrations are registered in `backend/src/app.rs` and watched by `backend/build.rs`. Tests run them against isolated in-memory SQLite databases with `refresh_database`.

No production or persistent local database file has been created or migrated, and no existing data has been changed. The recovered migrations had not been applied to a persistent database; initial-schema corrections were made before that first persistent migration. Later applied schema changes must be added as new migration files rather than editing an applied migration.

## Approved direction

- SQLite with WAL mode where appropriate for the persistent application database.
- Persistent database storage outside temporary release directories.
- Laravel Rust is the authoritative inventory and CMS data source.
- Monetary values are stored as integer minor currency units, never floating-point major units.
- Public API reads expose published content and public media only.

## Migrations

- `backend/database/migrations/2026_01_01_000000_create_catalog_tables.rs`
  - Creates `media_assets`, `categories`, `brands`, `conditions`, `products`, and `product_images` in dependency order.
- `backend/database/migrations/2026_01_01_000001_create_content_tables.rs`
  - Creates `pages`, `website_settings`, and `content_versions`.
- `backend/database/migrations/2026_01_01_000002_create_users_table.rs`
  - Creates administrator accounts with `is_admin` defaulting to `false`.
- `backend/database/migrations/2026_01_01_000003_create_sessions_table.rs`
  - Creates the framework session table using `laravel::session::table!`.

## Tables and relationships

### `media_assets`

Stores secure media metadata rather than exposing storage paths through the public API.

| Column | Type / constraint |
| --- | --- |
| `id` | Auto-incrementing primary key |
| `disk` | Text, default `local`; internal only |
| `path` | Unique text storage reference; internal only and skipped during model serialization |
| `visibility` | `public` or `private`, default `private` |
| `mime_type` | Text |
| `public_url` | Nullable public URL |
| `size_bytes` | Non-negative integer |
| `created_at`, `updated_at` | Non-null timestamps with current-time defaults |

`MediaAsset` has many `ProductImage` records. Public catalog queries join only rows whose `visibility` is `public`. Disk and path values are never included in API contracts. Database checks restrict visibility to `public`/`private`, require non-negative sizes, and require private assets to use the local disk with no `public_url`.

Administrative deletion checks product-image, category-image, and Open Graph references both before and inside a transaction. The stored object is moved to a same-disk trash path before transactional metadata deletion; a database failure triggers an attempted restore of the original path. Restoration and post-commit file cleanup errors are returned with a retry reference. Direct database deletion is not a substitute for these application safeguards.

### `categories`

| Column | Type / constraint |
| --- | --- |
| `id` | Primary key |
| `name`, `slug` | Text; `slug` is unique and indexed |
| `subtitle` | Nullable text |
| `image_media_id` | Nullable foreign key to `media_assets.id`; CMS deletion is blocked while referenced |
| `created_at`, `updated_at` | Non-null timestamps with current-time defaults |

A category has many products. A category belongs optionally to its image media asset.

### `brands`

| Column | Type / constraint |
| --- | --- |
| `id` | Primary key |
| `name`, `slug` | Text; `slug` is unique and indexed |
| `created_at`, `updated_at` | Non-null timestamps with current-time defaults |

A brand has many products.

### `conditions`

| Column | Type / constraint |
| --- | --- |
| `id` | Primary key |
| `name`, `slug` | Text; `slug` is unique and indexed |
| `sort_order` | Integer, default `0` |
| `created_at`, `updated_at` | Non-null timestamps with current-time defaults |

A condition has many products. The initial migration seeds `New`/`new`, `Demo`/`demo`, `Used`/`used`, and `As-is`/`as-is` with sort orders 1–4. Conditions remain CMS-managed; public filter validation checks the stored slugs so additional conditions work, while unknown values return `400`.

### `products`

| Column | Type / constraint |
| --- | --- |
| `id` | Primary key |
| `sku`, `slug` | Unique text |
| `name` | Text |
| `short_description`, `description` | Nullable text |
| `category_id`, `brand_id`, `condition_id` | Foreign keys; deletion is restricted while products reference them |
| `price_minor` | Nullable signed integer minor units; non-negative when present |
| `currency` | Three ASCII letters, default `USD` |
| `price_type` | `fixed` or `call_for_price`, default `fixed` |
| `stock_quantity` | Non-negative integer, default `0` |
| `stock_status` | `in_stock`, `low_stock`, or `out_of_stock` |
| `availability` | `available` or `unavailable`, default `available` |
| `featured` | Boolean, default `false` |
| `specifications` | JSON object, default `{}`; initial contract maps string keys to string values |
| `seo_title`, `seo_description` | Nullable SEO metadata |
| `canonical_url` | Nullable canonical URL |
| `og_title`, `og_description` | Nullable Open Graph metadata |
| `og_image_media_id` | Nullable foreign key to `media_assets.id`; CMS deletion is blocked while referenced |
| `status` | `draft`, `published`, or `unpublished`, default `draft` |
| `published_at` | Nullable timestamp |
| `created_at`, `updated_at` | Non-null timestamps with current-time defaults |

A check constraint requires fixed-price products to have a numeric `price_minor` and Call-for-Price products to have a null `price_minor`.

Indexes cover publication/featured state, category, brand, condition, price, and creation time. A product belongs to one category, brand, and condition, optionally belongs to an Open Graph media asset, and has many product images. Product-image position and primary-image changes are wrapped in database transactions.

For the current USD contract, `price_minor / 100` is exposed as the frontend-compatible numeric `price`; `priceMinor` retains the exact integer value. Call-for-Price products return `price: null` and `priceMinor: null`.

### `product_images`

| Column | Type / constraint |
| --- | --- |
| `id` | Primary key |
| `product_id` | Foreign key to `products.id`; deletion is restricted |
| `media_asset_id` | Foreign key to `media_assets.id`; deletion is restricted |
| `position` | Non-negative integer, default `0`; unique within a product |
| `is_primary` | Boolean, default `false` |
| `alt_text` | Nullable text |
| `created_at`, `updated_at` | Non-null timestamps with current-time defaults |

Each image belongs to one product and one media asset. Public image queries exclude private media. The API returns image position, primary state, alt text, and a public URL/reference only.

### `pages`

Contains `id`, `title`, unique `slug`, nullable `body`, `status`, nullable `seo_title`, nullable `seo_description`, and timestamps. `status` uses the same `draft` / `published` / `unpublished` states as products. Only published pages are returned by the public page endpoint.

### `website_settings`

Contains `id`, unique `setting_key`, JSON `setting_value` (default `{}`), and timestamps. Settings are managed through the authenticated admin screen; no public settings endpoint is exposed in this increment.

### `content_versions`

Contains `id`, `content_type`, string `content_id`, positive integer `version`, and `created_at`. The composite content type/ID index supports later cache-invalidation work. This table does not expose or modify content by itself.

## Publication and privacy rules

- Public product and page queries always include `status = 'published'`.
- Draft and unpublished products/pages return no public listing or detail data; unknown detail slugs return `404`.
- Private media is excluded by the media join, not merely hidden by the frontend.
- Media disk names and storage paths are internal and skipped during model serialization.
- Administrative fields and future private data must continue to use explicit public response contracts rather than serializing complete models.

## Authentication and sessions

### `users` and `sessions`

`users` stores administrator account data: `id`, `name`, unique `email`, nullable `email_verified_at`, `is_admin` (default `false`), password hash, remember token, and non-null timestamps with current-time defaults. The `admin:create` command explicitly creates an administrator; ordinary new users do not receive that role automatically.

`sessions` is created by the framework's `laravel::session::table!` migration. Tests use the memory session driver, while the persistent runtime configuration remains a later deployment task.

## Deferred tables

Carts, cart items, orders, order items, enquiries/leads, newsletter subscribers, CSV import batches, and administrative audit tables are intentionally not created in the current increment. They belong to their separately approved phases. Users and sessions are already implemented as described above.

## Verification

Migration tests use isolated in-memory SQLite databases with `sqlite::memory:`, one connection, and `refresh_database()`. Final verification passed formatting, locked compilation, Clippy with warnings denied, and all 30 Rust tests (16 admin, 10 catalog, 4 foundation). Product/page `created_at` and `updated_at` values are exposed as `createdAt`/`updatedAt`. No persistent database or production migration was created or run. See `DEVELOPMENT_LOG.md` and `PROJECT_STATUS.md` for the final command results.
