# API Documentation

## Status

Phase 2.1 implements and stabilizes public-read catalog and page endpoints in Laravel Rust. Phase 2.2 adds the authenticated admin/CMS handlers and media management described below. The API uses SQLite through the approved backend. The public API does not implement cart, checkout, orders, enquiries, or CSV operations. Secure public/private media serving, `updatedAt` timestamps, frontend-compatible response types, and database-backed condition filtering are verified.

The existing health/version routes remain available:

- `GET /up`
- `GET /api/version`

## Public endpoints

| Method | Endpoint | Purpose |
| --- | --- | --- |
| `GET` | `/api/v1/products` | Paginated, filtered, sorted product listing with facet counts |
| `GET` | `/api/v1/products/{slug}` | Published product detail by slug |
| `GET` | `/api/v1/categories` | Public categories with published-product listing counts |
| `GET` | `/api/v1/brands` | Public brands |
| `GET` | `/api/v1/conditions` | Public product conditions |
| `GET` | `/api/v1/pages/{slug}` | Published CMS page by slug |
| `GET` | `/media/{id}` | Inline file response only when the media asset is explicitly public |

The endpoints in the table are public read-only routes. No backend credentials or private API secrets are required by browser JavaScript. Draft and unpublished records are never returned; missing or non-published detail records return `404`.

## Authenticated admin/CMS routes

These routes require an authenticated session and `users.is_admin = true`; guests are redirected to login and non-administrators receive `403`.

| Area | Routes |
| --- | --- |
| Authentication | `GET/POST /login`, `POST /logout` |
| Products | `/admin/products`, `/admin/products/create`, `/admin/products/{id}/edit`, `/admin/products/{id}/update`, `/admin/products/{id}/delete` |
| Product images | `/admin/products/{id}/images`, `/admin/products/{id}/images/upload`, `/admin/product-images/{image_id}/update`, `/admin/product-images/{image_id}/delete` |
| Taxonomy | `/admin/categories`, `/admin/brands`, `/admin/conditions` with create/edit/update/delete routes |
| Pages | `/admin/pages` with create/edit/update/delete routes |
| Media | `/admin/media`, `/admin/media/{id}/download`, `/admin/media/{id}/delete` |
| Settings | `/admin/settings`, `/admin/settings/{id}/update`, `/admin/settings/{id}/delete` |

Web forms use CSRF tokens and method spoofing for update routes. Private media downloads use the authenticated admin route; anonymous `/media/{id}` requests return `404` for private assets.

## Product listing query parameters

Parameters may be supplied as repeated flat keys (`category=strength&category=cardio`) or bracketed keys (`category[]=strength&category[]=cardio`). Comma-separated values are also normalized by the service.

| Parameter | Type / default | Description |
| --- | --- | --- |
| `q` | String, optional | Search product name, SKU, short description, category, and brand |
| `category` | String array, optional | Category slugs; OR within this group |
| `brand` | String array, optional | Brand slugs; OR within this group |
| `condition` | String array, optional | Stored condition slugs; initial values are `new`, `demo`, `used`, and `as-is`; OR within this group |
| `price` | String array, optional | `under_5000`, `5000_10000`, `over_10000`, or `call_for_price`; OR within this group |
| `availability` | `available` or `unavailable`, optional | Filter product availability |
| `page` | Positive integer, default `1` | One-based result page |
| `per_page` | Positive integer, default `24`, maximum `100` | Rows per page |
| `limit` | Positive integer, optional | Frontend-compatible alias; overrides `per_page` when supplied |
| `sort` | `featured`, `newest`, `price_asc`, `price_desc`, `name_asc`, or `name_desc`; default `featured` | Server-side ordering |

Different filter groups are combined with AND. Selections inside one group are combined with OR. Invalid sort, condition, price, availability, page, limit, or page-size values return `400` with a JSON error. Condition values are checked against the `conditions` table, so conditions created through the CMS can be used immediately; unknown condition slugs are rejected.

### Price rules

For the current USD contract, thresholds are applied to integer minor units:

- `under_5000`: `price_minor < 500000`.
- `5000_10000`: `500000 <= price_minor <= 1000000`.
- `over_10000`: `price_minor > 1000000`.
- `call_for_price`: products whose price type is `call_for_price` and whose numeric price is null.

Call-for-Price products are excluded from numeric ranges. For numeric price sorting they appear after products with numeric prices. The API returns both the frontend-compatible major-unit `price` and exact integer `priceMinor`.

### Facet counts

Facet counts are disjunctive: a group's counts respect search and selections in other groups but ignore selections in its own group. Selected known options remain visible with `count: 0`. Unknown category/brand selections also remain visible with a zero count; unknown condition slugs are rejected by the validation rule above.

The response includes `filters.categories`, `filters.brands`, `filters.conditions`, `filters.prices`, and `filters.availability`. Each option contains `value`, `label`, `count`, and `selected`.

## Response contracts

JSON field names use camelCase to match the frontend TypeScript contracts. IDs are strings. Optional metadata fields are omitted when null; `price` and `priceMinor` remain explicit null values for Call-for-Price products.

### `GET /api/v1/products`

```json
{
  "data": [
    {
      "id": "1",
      "sku": "FIXED-001",
      "slug": "published-fixed",
      "name": "Published Fixed",
      "shortDescription": "A published product",
      "brand": { "id": "1", "name": "Technogym", "slug": "technogym" },
      "category": {
        "id": "1",
        "name": "Strength",
        "slug": "strength",
        "image": "/images/products/public.webp",
        "listingCount": 2,
        "subtitle": "Strength equipment"
      },
      "condition": "new",
      "price": 7499,
      "priceMinor": 749900,
      "priceType": "fixed",
      "currency": "USD",
      "stockQuantity": 4,
      "stockStatus": "in_stock",
      "availability": "available",
      "featured": true,
      "image": "/images/products/public.webp",
      "imageAlt": "Public product image",
      "images": [
        {
          "id": "1",
          "url": "/images/products/public.webp",
          "altText": "Public product image",
          "position": 0,
          "isPrimary": true
        }
      ],
      "specifications": { "warranty": "2 years" },
      "seo": { "title": "Published product" },
      "createdAt": "2026-01-01T00:00:00Z",
      "updatedAt": "2026-01-01T00:00:00Z",
      "publishedAt": "2026-01-01T00:00:00Z"
    }
  ],
  "meta": {
    "page": 1,
    "perPage": 24,
    "total": 1,
    "lastPage": 1,
    "hasMorePages": false
  },
  "filters": {
    "categories": [
      { "value": "strength", "label": "Strength", "count": 1, "selected": false }
    ],
    "brands": [],
    "conditions": [],
    "prices": [],
    "availability": []
  }
}
```

The example is illustrative; actual values and facet arrays depend on the database and current query.

### Product detail

`GET /api/v1/products/{slug}` returns one product object using the same fields as an item in `data`. It does not return draft, unpublished, private-media, disk, or storage-path data.

### Taxonomy endpoints

- Categories return `id`, `name`, `slug`, `image`, `listingCount`, and optional `subtitle`.
- Brands return `id`, `name`, and `slug`.
- Conditions return `id`, `name`, and `slug`.

### Pages

`GET /api/v1/pages/{slug}` returns `id`, `title`, `slug`, optional `body`, `seo`, `createdAt`, and `updatedAt`. Only published pages are available.

## Errors

- `400 Bad Request`: invalid query parameter value or pagination input.
- `404 Not Found`: missing product/page, a product/page that is not published, a missing media asset, or a private media asset requested anonymously.
- `500 Internal Server Error`: unexpected database or server failure; internal details are not part of the public contract.

## Media security

Public responses use only media rows with `visibility = 'public'`. `media_assets.disk` and `media_assets.path` are internal and skipped during model serialization. A stored public media URL is used when present; otherwise the API uses `/media/{id}`, which serves only explicitly public assets inline. Anonymous requests for private IDs return `404`, and private/admin downloads use the authenticated `/admin/media/{id}/download` route. Private media paths and IDs are never exposed as public image data.

The root-relative `/media/{id}` fallback requires the approved same-origin Nginx proxy. Stored absolute public URLs and the backend `APP_URL` must also be checked during Phase 3/production configuration so media links resolve to the intended public origin.

## Deferred API work

Content-version cache invalidation, durable login throttling, server-side cart, checkout/orders, customer enquiry forms, CSV import/export, persistent runtime configuration, and production media/proxy configuration remain deferred. Astro integration will consume the public contracts through a separate frontend service without exposing backend secrets. Administrative authentication and CMS/media management are implemented in Phase 2.2 as documented above.
