import { mockBrands, mockCategories, mockProducts } from '../data/mockCatalog';
import type {
  Brand,
  Category,
  PriceRange,
  Product,
  ProductQuery,
  ProductSort,
} from '../types';

export interface CatalogService {
  listProducts(query?: ProductQuery): Promise<Product[]>;
  listCategories(): Promise<Category[]>;
  listBrands(): Promise<Brand[]>;
  getFeaturedProducts(limit?: number): Promise<Product[]>;
  getProductBySlug(slug: string): Promise<Product | undefined>;
}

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
  const difference = direction === 'asc' ? a.price - b.price : b.price - a.price;
  return difference;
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

export class MockCatalogService implements CatalogService {
  async listCategories(): Promise<Category[]> {
    return [...mockCategories];
  }

  async listBrands(): Promise<Brand[]> {
    return [...mockBrands];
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

    sortProducts(products, query.sort ?? 'featured');

    if (query.limit !== undefined) {
      products = products.slice(0, Math.max(0, Math.floor(query.limit)));
    }

    return products;
  }

  async getFeaturedProducts(limit = 6): Promise<Product[]> {
    return this.listProducts({ sort: 'featured', limit });
  }

  async getProductBySlug(slug: string): Promise<Product | undefined> {
    return mockProducts.find((product) => product.slug === slug);
  }
}

export const catalogService: CatalogService = new MockCatalogService();
