export type ProductCondition = string;
export type StockStatus = 'in_stock' | 'low_stock' | 'out_of_stock';
export type Currency = string;

export type ProductSort =
  | 'featured'
  | 'newest'
  | 'price_asc'
  | 'price_desc'
  | 'name_asc'
  | 'name_desc';

export type PriceRange = 'under_5000' | '5000_10000' | 'over_10000' | 'call_for_price';

export interface Brand {
  id: string;
  name: string;
  slug: string;
}

export interface Category {
  id: string;
  name: string;
  slug: string;
  image: string;
  listingCount: number;
  subtitle?: string;
}

export interface Product {
  id: string;
  slug: string;
  name: string;
  brand: Brand;
  category: Category;
  condition: ProductCondition;
  price: number | null;
  currency: Currency;
  image: string;
  imageAlt: string;
  featured: boolean;
  createdAt: string;
  stockStatus: StockStatus;
  sku?: string;
  priceMinor?: number | null;
  priceType?: 'fixed' | 'call_for_price';
  stockQuantity?: number;
  availability?: 'available' | 'unavailable';
  images?: ProductImageResponse[];
  specifications?: Record<string, string>;
  seo?: SeoResponse;
  updatedAt?: string;
  publishedAt?: string;
}

export interface ProductImageResponse {
  id: string;
  url: string;
  altText: string;
  position: number;
  isPrimary: boolean;
}

export interface SeoResponse {
  title?: string;
  description?: string;
  canonicalUrl?: string;
  ogTitle?: string;
  ogDescription?: string;
  ogImage?: string;
}

/** Full public API product representation; the UI-facing Product remains mock-compatible. */
export type ProductResponse = Omit<Product, 'condition' | 'currency'> & {
  condition: string;
  currency: string;
  sku: string;
  shortDescription?: string;
  description?: string;
  priceMinor: number | null;
  priceType: 'fixed' | 'call_for_price';
  stockQuantity: number;
  availability: 'available' | 'unavailable';
  images: ProductImageResponse[];
  specifications: Record<string, string>;
  seo: SeoResponse;
  publishedAt?: string;
  updatedAt: string;
};

export interface PaginationMeta {
  page: number;
  perPage: number;
  total: number;
  lastPage: number;
  hasMorePages: boolean;
}

export interface FilterOption {
  value: string;
  label: string;
  count: number;
  selected: boolean;
}

export interface CatalogFacets {
  categories: FilterOption[];
  brands: FilterOption[];
  conditions: FilterOption[];
  prices: FilterOption[];
  availability: FilterOption[];
}

export interface CatalogListResponse {
  data: ProductResponse[];
  meta: PaginationMeta;
  filters: CatalogFacets;
}

export interface Condition {
  id: string;
  name: string;
  slug: string;
}

export interface PageSectionResponse {
  id: string;
  key: string;
  sectionType: string;
  position: number;
  enabled: boolean;
  content: Record<string, unknown>;
}

export interface PageResponse {
  id: string;
  title: string;
  slug: string;
  body?: string;
  templateId: string;
  templateSlug: string;
  schemaVersion: number;
  sections: PageSectionResponse[];
  seo: SeoResponse;
  publishedAt?: string;
  createdAt: string;
  updatedAt: string;
}

export interface GlobalContentResponse {
  key: string;
  document: Record<string, unknown>;
  schemaVersion: number;
  publishedAt?: string;
  updatedAt: string;
}

export interface CatalogPage {
  products: Product[];
  meta: PaginationMeta;
  filters: CatalogFacets;
}

export interface ProductQuery {
  search?: string;
  categories?: string[];
  brands?: string[];
  conditions?: string[];
  priceRanges?: PriceRange[];
  sort?: ProductSort;
  limit?: number;
  page?: number;
  perPage?: number;
  availability?: 'available' | 'unavailable';
}

export interface CartItem {
  productId: string;
  quantity: number;
}

export interface OrderItem extends CartItem {
  unitPrice: number;
  lineTotal: number;
}

export type OrderStatus = 'pending_review' | 'confirmed' | 'completed' | 'cancelled';

export interface Order {
  id: string;
  items: OrderItem[];
  subtotal: number;
  currency: Currency;
  status: OrderStatus;
  createdAt: string;
}
