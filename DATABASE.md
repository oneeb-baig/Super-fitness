# Database

## Status

No database schema, migrations, or database files have been implemented yet.

## Approved direction

- SQLite with WAL mode where appropriate.
- Persistent database storage outside temporary release directories.
- Laravel Rust is the authoritative inventory and order data source.

## Proposed entities

- Catalog: categories, brands, product conditions, products, specifications, media assets, and product images.
- Content: pages, website settings, and content versions for cache invalidation.
- Commerce: carts, cart items, orders, and order items with historical price snapshots.
- Customer data: leads and newsletter subscribers.
- CSV processing: import batches and row-level validation results.
- Authentication: administrator users and backend-supported session storage.

Exact tables, columns, indexes, relationships, and migrations will be documented and verified before implementation.

## Phase 1 frontend contracts

The frontend currently defines reusable TypeScript interfaces for products, categories, brands, conditions, cart items, and orders. These interfaces describe the intended domain model only; they are not implemented database tables or migrations. Phase 2 will map the approved API/domain contracts to SQLite.
