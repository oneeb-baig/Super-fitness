export type ProductCondition = 'new' | 'used' | 'demo' | 'as-is';
export type StockStatus = 'in_stock' | 'low_stock' | 'out_of_stock';
export type Currency = 'USD';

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
}

export interface ProductQuery {
  search?: string;
  categories?: string[];
  brands?: string[];
  conditions?: ProductCondition[];
  priceRanges?: PriceRange[];
  sort?: ProductSort;
  limit?: number;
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
