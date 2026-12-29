# API Documentation

## Status

The Laravel Rust backend provides published-only catalog, registered-page, blog, and global Header/Footer APIs, plus authenticated admin/CMS routes. SQLite is the authoritative data source. Product order requests are implemented; cart, payment checkout, enquiries, and CSV operations are not implemented.

Health/version routes remain available:

- `GET /up`
- `GET /api/version`

## Public endpoints

| Method | Endpoint | Purpose |
| --- | --- | --- |
| `GET` | `/api/v1/products` | Paginated, filtered, sorted products with facet counts |
| `GET` | `/api/v1/products/{slug}` | Published product detail |
| `POST` | `/api/v1/orders` | Create a validated no-payment product order request |
| `GET` | `/api/v1/categories` | Categories with published-product listing counts |
| `GET` | `/api/v1/brands` | Public brands |
| `GET` | `/api/v1/conditions` | CMS-managed product conditions |
| `GET` | `/api/v1/blogs` | Published blog listing, including disabled empty-body placeholders |
| `GET` | `/api/v1/blogs/{slug}` | Published blog detail with non-empty body content |
| `GET` | `/api/v1/pages` | Published registered/legacy pages |
| `GET` | `/api/v1/pages/{slug}` | Published page by slug |
| `GET` | `/api/v1/pages/home` | Homepage alias for the registered `home` page |
| `GET` | `/api/v1/pages/product-details` | Published reusable Product details template |
| `GET` | `/api/v1/global/{key}` | Published global document (`header` or `footer`) |
| `GET` | `/api/v1/header` | Published global Header |
| `GET` | `/api/v1/footer` | Published global Footer |
| `GET` | `/media/{id}` | Inline media only when explicitly public |

All public detail/list endpoints exclude draft and unpublished records. Missing or non-published detail records return `404`. Disabled page sections are omitted from public page responses.

### Order requests

`POST /api/v1/orders` accepts JSON with `product_id` or `product_slug`, `customer_name` (or `name`), `email`, required `phone`, optional `notes`, and optional `quantity` from 1 to 20 (default 1). The optional `phone_country_code` field (alias `country_code`) accepts a leading `+` followed by 1–3 digits and defaults to `+1` for national-only API requests; the Astro form sends it explicitly and defaults to the USA code `+1`. USA/Canada `+1` numbers require exactly 10 national digits with a first digit from 2–9. Other valid country-code prefixes allow 7–14 national digits with at most 15 digits including the prefix. Stored numbers are normalized to `+<country-code><national-digits>` without spaces or punctuation.

The `website` field is a honeypot and must remain empty. The endpoint allows 10 requests per client per minute. It only orders published, available products and reads the product, SKU, currency, and price from SQLite in a transaction; browser-supplied prices are ignored. A successful response contains `orderNumber`, `status`, `productName`, `quantity`, `totalMinor`, and `currency`, with `status = pending_review`. Call-for-price requests use a zero numeric snapshot and are labelled “Price to confirm” in the CMS. No payment is collected.

The reusable Product details template is available at `GET /api/v1/pages/product-details` only while published. Its sections contain reusable presentation content; product-specific data continues to come from `GET /api/v1/products/{slug}`.

Authenticated administrators can update an order with `POST /admin/orders/{id}/status` using `status=processing` or `status=completed` and the existing CSRF protection. The allowed workflow is `pending_review` or `confirmed` → `processing` → `completed`; other transitions return validation errors. The CMS labels `processing` as **In process**.

## Product listing query parameters

Parameters may be repeated flat keys (`category=strength&category=cardio`) or bracketed keys (`category[]=strength&category[]=cardio`). Comma-separated values are normalized by the service.

| Parameter | Type / default | Description |
| --- | --- | --- |
| `q` | String, optional | Search name, SKU, short description, category, and brand |
| `category` | String array, optional | Category slugs; OR within this group |
| `brand` | String array, optional | Brand slugs; OR within this group |
| `condition` | String array, optional | Stored condition slugs; OR within this group |
| `price` | String array, optional | `under_5000`, `5000_10000`, `over_10000`, or `call_for_price` |
| `availability` | `available` or `unavailable`, optional | Availability filter |
| `page` | Positive integer, default `1` | One-based result page |
| `per_page` | Positive integer, default `24`, maximum `100` | Rows per page |
| `limit` | Positive integer, optional | Alias overriding `per_page` |
| `sort` | `featured`, `newest`, `price_asc`, `price_desc`, `name_asc`, or `name_desc`; default `featured` | Server-side ordering |

Different groups use AND; selections within one group use OR. Invalid sort, condition, price, availability, page, limit, or page-size values return `400`.

### Price and facet rules

Thresholds use integer minor units:

- `under_5000`: `price_minor < 500000`.
- `5000_10000`: `500000 <= price_minor <= 1000000`.
- `over_10000`: `price_minor > 1000000`.
- `call_for_price`: Call-for-Price products with no numeric price.

Call-for-Price products are excluded from numeric ranges and follow numeric products in price sorting. Facet counts are disjunctive: each group respects other groups but ignores its own selections. Selected known options remain visible with `count: 0`; unknown category/brand selections also remain visible with zero count, while unknown condition slugs are rejected.

## Response contracts

Outer JSON fields use camelCase to match frontend TypeScript contracts. IDs are strings. Null optional metadata is omitted where applicable; `price` and `priceMinor` remain explicit nulls for Call-for-Price products.

### Products

`GET /api/v1/products` returns:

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

The example is illustrative. `GET /api/v1/products/{slug}` returns one product using the same fields. Private media, disk names, and storage paths are never included.

### Taxonomy

- Categories return `id`, `name`, `slug`, `image`, `listingCount`, and optional `subtitle`.
- Brands return `id`, `name`, and `slug`.
- Conditions return `id`, `name`, and `slug`.

### Blogs

`GET /api/v1/blogs` returns published blog objects with `id`, `title`, `slug`, optional `eyebrow`, `excerpt`, `body`, `image`, optional `imageAlt`, optional `publishedAt`, `createdAt`, and `updatedAt`. Empty-body placeholders are included in the listing so the frontend can render them without links. `GET /api/v1/blogs/{slug}` returns `404` for draft, unpublished, missing, or empty-body posts. Private media produces an empty `image` value and never exposes storage paths.

### Registered pages

`GET /api/v1/pages/{slug}` and `/api/v1/pages` return page objects with:

- `id`, `title`, `slug`, and optional legacy `body`.
- `templateId`, `templateSlug`, and `schemaVersion`.
- `sections`: an ordered array of enabled sections with `id`, `key`, `sectionType`, `position`, `enabled`, and typed JSON `content`.
- `seo`, optional `publishedAt`, `createdAt`, and `updatedAt`.

Section content uses the registered schema's field keys (for example `heading`, `background_image`, and `items`). It is structured JSON, not raw HTML or Astro source.

CMS URL fields accept root-relative local paths, `tel:`, `mailto:`, and valid HTTPS URLs. A bare domain such as `mis.technotch.dev` is normalized to `https://mis.technotch.dev` before storage. Unsafe schemes and malformed authorities are rejected. Admin section validation errors include field paths and are rendered beside the corresponding input with a red highlight.

For the Homepage `inventory_preview` section, `content.limit = 0` returns all published products in the frontend preview; a positive number limits the number shown. The current local Homepage uses `0`.

### Global Header and Footer

`GET /api/v1/global/{key}`, `/api/v1/header`, and `/api/v1/footer` return:

```json
{
  "key": "header",
  "document": {
    "logo_src": "/images/logo-full.webp",
    "logo_alt": "Super Fitness",
    "logo_href": "/",
    "navigation": [
      { "label": "HOME", "url": "/", "visible": true }
    ]
  },
  "schemaVersion": 1,
  "publishedAt": "2026-12-28T00:00:00Z",
  "updatedAt": "2026-12-28T00:00:00Z"
}
```

The `document` object intentionally retains the registered schema's field keys, including snake_case keys such as `logo_src` and `navigation_links`. The outer response metadata uses camelCase. Draft and unpublished global documents return `404`.

## Authenticated admin/CMS routes

These routes require an authenticated, active session and the route’s specific effective permission. Browser guests use the existing login redirect; JSON guests receive `401`, and authenticated users without the required permission receive `403`. Suspended accounts are rejected even when an existing session cookie is reused.

| Area | Routes |
| --- | --- |
| Authentication | `GET/POST /login`, `POST /logout` |
| Products | `/admin/products` with create/edit/update/delete routes |
| Product images | `/admin/products/{id}/images`, `/admin/products/{id}/images/upload`, `/admin/product-images/{image_id}/update`, `/admin/product-images/{image_id}/delete` |
| Taxonomy | `/admin/categories`, `/admin/brands`, `/admin/conditions` with create/edit/update/delete routes |
| Pages | `/admin/pages` with create/edit/update/delete routes and section editor actions |
| Blogs | `/admin/blogs` with create/edit/update/delete routes and publication checks |
| Header | `GET /admin/header`, `POST /admin/header/update` |
| Footer | `GET /admin/footer`, `POST /admin/footer/update` |
| Orders | `GET /admin/orders`; `POST /admin/orders/{id}/status` for permitted In process/Completed transitions |
| Users | `/admin/users` with create/edit/update, suspend/reactivate/delete, and individual permission-override routes |
| Roles and permissions | `/admin/roles` with create/edit/update/delete routes and grouped permission grants |
| Audit | `GET /admin/audit` and `GET /admin/audit/export` |
| Media | `/admin/media`, `/admin/media/{id}/preview`, `/admin/media/{id}/download`, `/admin/media/{id}/delete` |
| Media picker | `GET /admin/media/library`, `POST /admin/media/library/upload` |
| Settings | `/admin/settings`, `/admin/settings/{id}/update`, `/admin/settings/{id}/delete` |

The default role matrix is:

| Role | Default access |
| --- | --- |
| Super Admin | Full permission catalog, protected settings, users, roles, AI/MCP configuration foundations, and audit. The Super Admin role always retains full access. |
| Admin | Regular product/taxonomy/page/blog/Header/Footer/SEO/media/order operations, permitted non-Super-Admin user management, role viewing, ordinary settings, and audit viewing. No AI/MCP credentials, protected role administration, or critical security settings. |
| Moderator | Dashboard, page/section and blog draft editing, Header/Footer/SEO, and approved media upload/edit. No product, order, user, role, or system-settings administration; blog/page publishing requires separate grants. |
| Product Manager | Dashboard, product editing, taxonomy/media, and order review/status updates. No page/homepage/blog/Header/Footer/SEO, user, role, AI/MCP, or system-settings administration. |

Individual `allow` and `deny` overrides are resolved after role grants; explicit deny wins for non-Super-Admin users. Protected permissions cannot be granted to lower roles or lower-role users. Only Super Admin can create/promote/demote Super Admin accounts, and the last active Super Admin cannot be removed or demoted.

Web forms use CSRF tokens and method spoofing for update routes. Private media downloads and inline CMS previews use authenticated admin routes; anonymous `/media/{id}` requests for private assets return `404`.

The media-picker library endpoint returns an array of camelCase presentation items with `id`, `publicUrl`, `previewUrl`, `visibility`, `mimeType`, and `sizeBytes`. Private items have a null `publicUrl` and an authenticated `/admin/media/{id}/preview` URL; disk names and storage paths are never returned. For public Astro-owned `/images/...` assets, `previewUrl` is absolute using the optional `FRONTEND_URL` setting, while `publicUrl` remains the original Astro-relative content URL. The Media index uses the same `previewUrl` values for its image elements and links. The upload endpoint accepts multipart `file` and `visibility` fields, enforces the existing 5120 KB image limit and CSRF middleware, and returns the same item shape as JSON. Page/Header/Footer pickers only select public assets and force Public uploads; product/category media-ID pickers can retain authorized private assets.

## Errors

- `401 Unauthorized`: unauthenticated JSON/API request.
- `403 Forbidden`: authenticated user lacks the required effective permission or attempts a protected privileged operation.
- `400 Bad Request`: invalid catalog query or pagination input.
- `404 Not Found`: missing/non-published product, page, blog (including empty-body detail), or global content; missing/private media requested anonymously.
- `422 Unprocessable Entity`: invalid CMS input, content schema, or order-request input.
- `429 Too Many Requests`: the order-request throttle has been exceeded.
- `500 Internal Server Error`: unexpected database/server failure; internal details are not public contract data.

## Media security

Public responses use only media rows with `visibility = 'public'`. A stored public URL is used when present; otherwise the API uses `/media/{id}`, which serves only explicitly public assets inline. Private media requires the authenticated `/admin/media/{id}/download` route for downloads or `/admin/media/{id}/preview` for CMS inline thumbnails. Root-relative media URLs require the approved same-origin Nginx proxy; production URL/proxy verification remains pending. For legacy public library rows without a stored URL, the picker resolves `/media/{id}` against the authenticated backend origin rather than the Astro origin.

## Deferred API work

Content-version cache invalidation, durable login throttling, server-side cart, payment checkout, customer enquiry forms, public customer account registration, full order administration, and production media/proxy configuration remain deferred. Audit CSV export is implemented for authorized CMS users. Astro consumes these public contracts through `frontend/src/services` without exposing backend secrets.
