import { mockBrands, mockCategories, mockProducts } from '../data/mockCatalog';
import type {
  Brand,
  CatalogFacets,
  CatalogListResponse,
  CatalogPage,
  Category,
  Condition,
  PaginationMeta,
  PriceRange,
  Product,
  ProductQuery,
  ProductResponse,
  ProductSort,
} from '../types';

export interface CatalogService {
  listProducts(query?: ProductQuery): Promise<Product[]>;
  listProductPage(query?: ProductQuery): Promise<CatalogPage>;
  listCategories(): Promise<Category[]>;
  listBrands(): Promise<Brand[]>;
  listConditions(): Promise<Condition[]>;
  getFeaturedProducts(limit?: number): Promise<Product[]>;
  getProductBySlug(slug: string): Promise<Product | undefined>;
}

const API_ROOT = import.meta.env.PUBLIC_API_URL ?? 'http://127.0.0.1:8000/api/v1';

export class ApiError extends Error {
  constructor(readonly status: number, message: string) {
    super(message);
    this.name = 'ApiError';
  }
}

export const isNetworkFailure = (error: unknown): boolean =>
  error instanceof ApiError && error.status === 0;

const invalidApiResponse = () => new ApiError(502, 'The backend API returned an invalid response shape.');

const expectArray = <T>(value: unknown): T[] => {
  if (!Array.isArray(value)) throw invalidApiResponse();
  return value as T[];
};

const matchesPriceRange = (product: Product, range: PriceRange): boolean => {
  switch (range) {
    case 'under_5000':
      return product.price !== null && product.price < 5000;
    case '5000_10000':
      return product.price !== null && product.price >= 5000 && product.price <= 10000;
    case 'over_10000':
      return product.price !== null && product.price > 10000;
    case 'call_for_price':
      return product.price === null;
  }
};

const compareNames = (a: Product, b: Product): number => a.name.localeCompare(b.name);

const comparePrices = (a: Product, b: Product, direction: 'asc' | 'desc'): number => {
  if (a.price === null && b.price === null) return compareNames(a, b);
  if (a.price === null) return 1;
  if (b.price === null) return -1;
  return direction === 'asc' ? a.price - b.price : b.price - a.price;
};

const sortProducts = (products: Product[], sort: ProductSort): Product[] => {
  switch (sort) {
    case 'newest':
      return products.sort((a, b) => b.createdAt.localeCompare(a.createdAt));
    case 'price_asc':
      return products.sort((a, b) => comparePrices(a, b, 'asc'));
    case 'price_desc':
      return products.sort((a, b) => comparePrices(a, b, 'desc'));
    case 'name_asc':
      return products.sort(compareNames);
    case 'name_desc':
      return products.sort((a, b) => compareNames(b, a));
    case 'featured':
      return products.sort(
        (a, b) => Number(b.featured) - Number(a.featured) || b.createdAt.localeCompare(a.createdAt),
      );
  }
};

const mockConditions: Condition[] = [
  { id: 'condition-new', name: 'New', slug: 'new' },
  { id: 'condition-demo', name: 'Demo', slug: 'demo' },
  { id: 'condition-used', name: 'Used', slug: 'used' },
  { id: 'condition-as-is', name: 'As-is', slug: 'as-is' },
];

const emptyFacets = (): CatalogFacets => ({
  categories: [],
  brands: [],
  conditions: [],
  prices: [],
  availability: [],
});

const meta = (page: number, perPage: number, total: number): PaginationMeta => ({
  page,
  perPage,
  total,
  lastPage: Math.max(1, Math.ceil(total / perPage)),
  hasMorePages: page < Math.max(1, Math.ceil(total / perPage)),
});

export class MockCatalogService implements CatalogService {
  async listCategories(): Promise<Category[]> {
    return [...mockCategories];
  }

  async listBrands(): Promise<Brand[]> {
    return [...mockBrands];
  }

  async listConditions(): Promise<Condition[]> {
    return [...mockConditions];
  }

  async listProducts(query: ProductQuery = {}): Promise<Product[]> {
    let products = [...mockProducts];
    const search = query.search?.trim().toLowerCase();

    if (search) {
      products = products.filter((product) =>
        [product.name, product.brand.name, product.category.name, product.condition]
          .join(' ')
          .toLowerCase()
          .includes(search),
      );
    }
    if (query.categories?.length) {
      products = products.filter((product) => query.categories?.includes(product.category.slug));
    }
    if (query.brands?.length) {
      products = products.filter((product) => query.brands?.includes(product.brand.slug));
    }
    if (query.conditions?.length) {
      products = products.filter((product) => query.conditions?.includes(product.condition));
    }
    if (query.priceRanges?.length) {
      products = products.filter((product) =>
        query.priceRanges?.some((range) => matchesPriceRange(product, range)),
      );
    }
    if (query.availability) {
      products = products.filter((product) =>
        query.availability === 'available'
          ? product.stockStatus !== 'out_of_stock'
          : product.stockStatus === 'out_of_stock',
      );
    }

    sortProducts(products, query.sort ?? 'featured');
    if (query.limit !== undefined) {
      products = products.slice(0, Math.max(0, Math.floor(query.limit)));
    }
    return products;
  }

  async listProductPage(query: ProductQuery = {}): Promise<CatalogPage> {
    const all = await this.listProducts({ ...query, limit: undefined });
    const page = Math.max(1, Math.floor(query.page ?? 1));
    const perPage = Math.max(1, Math.floor(query.perPage ?? 24));
    const start = (page - 1) * perPage;
    return {
      products: all.slice(start, start + perPage),
      meta: meta(page, perPage, all.length),
      filters: emptyFacets(),
    };
  }

  async getFeaturedProducts(limit = 6): Promise<Product[]> {
    return this.listProducts({ sort: 'featured', limit });
  }

  async getProductBySlug(slug: string): Promise<Product | undefined> {
    return mockProducts.find((product) => product.slug === slug);
  }
}

export async function apiRequest<T>(path: string, params?: URLSearchParams): Promise<T> {
  const url = new URL(`${API_ROOT}${path}`);
  if (params) url.search = params.toString();
  let response: Response;
  try {
    response = await fetch(url, {
      cache: 'no-store',
      headers: { Accept: 'application/json' },
    });
  } catch {
    throw new ApiError(0, 'The backend API is unreachable.');
  }
  if (!response.ok) throw new ApiError(response.status, `API request failed: ${response.status}`);
  try {
    return (await response.json()) as T;
  } catch {
    throw new ApiError(502, 'The backend API returned invalid JSON.');
  }
}

class HttpCatalogService implements CatalogService {
  private async request<T>(path: string, params?: URLSearchParams): Promise<T> {
    return apiRequest<T>(path, params);
  }

  private async requestArray<T>(path: string): Promise<T[]> {
    return expectArray<T>(await this.request<unknown>(path));
  }

  private productParams(query: ProductQuery): URLSearchParams {
    const params = new URLSearchParams();
    if (query.search) params.set('q', query.search);
    query.categories?.forEach((value) => params.append('category[]', value));
    query.brands?.forEach((value) => params.append('brand[]', value));
    query.conditions?.forEach((value) => params.append('condition[]', value));
    query.priceRanges?.forEach((value) => params.append('price[]', value));
    if (query.availability) params.set('availability', query.availability);
    params.set('sort', query.sort ?? 'featured');
    params.set('page', String(query.page ?? 1));
    params.set('per_page', String(query.perPage ?? query.limit ?? 24));
    return params;
  }

  async listProductPage(query: ProductQuery = {}): Promise<CatalogPage> {
    const response = await this.request<CatalogListResponse>('/products', this.productParams(query));
    if (!response || !Array.isArray(response.data) || !response.meta || !response.filters) {
      throw invalidApiResponse();
    }
    return {
      products: response.data.map(mapProduct),
      meta: response.meta,
      filters: response.filters,
    };
  }

  async listProducts(query: ProductQuery = {}): Promise<Product[]> {
    return (await this.listProductPage({ ...query, page: query.page ?? 1, perPage: query.perPage ?? query.limit ?? 100 })).products;
  }

  async listCategories(): Promise<Category[]> {
    return this.requestArray<Category>('/categories');
  }

  async listBrands(): Promise<Brand[]> {
    return this.requestArray<Brand>('/brands');
  }

  async listConditions(): Promise<Condition[]> {
    return this.requestArray<Condition>('/conditions');
  }

  async getFeaturedProducts(limit = 6): Promise<Product[]> {
    return this.listProducts({ sort: 'featured', limit });
  }

  async getProductBySlug(slug: string): Promise<Product | undefined> {
    try {
      const response = await this.request<ProductResponse>(`/products/${encodeURIComponent(slug)}`);
      if (!response || typeof response !== 'object' || Array.isArray(response)) {
        throw invalidApiResponse();
      }
      return mapProduct(response);
    } catch (error) {
      if (error instanceof ApiError && error.status === 404) return undefined;
      throw error;
    }
  }
}

const mapProduct = (response: ProductResponse): Product => ({
  id: response.id,
  slug: response.slug,
  name: response.name,
  brand: response.brand,
  category: response.category,
  condition: response.condition,
  price: response.price,
  currency: response.currency,
  image: response.image,
  imageAlt: response.imageAlt,
  featured: response.featured,
  createdAt: response.createdAt,
  stockStatus: response.stockStatus,
  sku: response.sku,
  priceMinor: response.priceMinor,
  priceType: response.priceType,
  stockQuantity: response.stockQuantity,
  availability: response.availability,
  images: response.images,
  specifications: response.specifications,
  seo: response.seo,
  updatedAt: response.updatedAt,
  publishedAt: response.publishedAt,
});

export class ResilientCatalogService implements CatalogService {
  constructor(
    private readonly api = new HttpCatalogService(),
    private readonly mock = new MockCatalogService(),
  ) {}

  private async fallback<T>(api: () => Promise<T>, mock: () => Promise<T>): Promise<T> {
    try {
      return await api();
    } catch (error) {
      if (isNetworkFailure(error)) return mock();
      throw error;
    }
  }

  listProductPage(query: ProductQuery = {}): Promise<CatalogPage> {
    return this.fallback(() => this.api.listProductPage(query), () => this.mock.listProductPage(query));
  }

  listProducts(query: ProductQuery = {}): Promise<Product[]> {
    return this.fallback(
      () => this.api.listProducts({ ...query, perPage: query.perPage ?? query.limit ?? 100 }),
      () => this.mock.listProducts(query),
    );
  }

  listCategories(): Promise<Category[]> {
    return this.fallback(() => this.api.listCategories(), () => this.mock.listCategories());
  }

  listBrands(): Promise<Brand[]> {
    return this.fallback(() => this.api.listBrands(), () => this.mock.listBrands());
  }

  listConditions(): Promise<Condition[]> {
    return this.fallback(() => this.api.listConditions(), () => this.mock.listConditions());
  }

  getFeaturedProducts(limit = 6): Promise<Product[]> {
    return this.listProducts({ sort: 'featured', limit });
  }

  getProductBySlug(slug: string): Promise<Product | undefined> {
    return this.fallback(() => this.api.getProductBySlug(slug), () => this.mock.getProductBySlug(slug));
  }
}

export const catalogService: CatalogService = new ResilientCatalogService();
