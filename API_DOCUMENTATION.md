# API Documentation

## Status

The API is proposed but not implemented yet. This document will be updated with exact routes, request structures, response structures, authentication requirements, and error responses before backend implementation.

## Phase 1 frontend data contract

Astro currently retrieves temporary data through `frontend/src/services/catalog.ts`. The inventory page accepts `q`, `category`, `brand`, `condition`, `price`, and `sort` query parameters for mock filtering. These are frontend URLs, not backend API endpoints; no fake API is exposed.

## Proposed public endpoints

- `GET /api/v1/pages/{slug}`
- `GET /api/v1/products`
- `GET /api/v1/products/{slug}`
- `GET /api/v1/categories`
- `GET /api/v1/brands`
- `GET /api/v1/conditions`

## Proposed filtering contract

- Server-side filtering, pagination, sorting, and dynamic facet counts.
- OR logic within each filter group and AND logic between groups.
- Category, brand, condition, availability, and price-range filters.
- Shareable URL query parameters and removable filter indicators.
- Call-for-price products are excluded from numeric price-range filtering and sorted after numeric prices.

## Proposed commerce and forms

- Secure server-side cart operations.
- Order submission with authoritative database prices and `pending_review` status.
- Customer contact, selling, shipping, pickup, and newsletter endpoints.
- No payment processing, shipping charges, or tax calculations until separately approved.

## Security requirements

Draft and unpublished content must never be exposed publicly. Administrative routes require authentication and authorization. Cart, checkout, and form mutations require appropriate CSRF protection and validation.
