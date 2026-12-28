import type {
  Brand,
  Category,
  Condition,
  PriceRange,
  ProductCondition,
  ProductSort,
} from '../types';
import {
  conditionOptions,
  priceOptions,
  sidebarBrandOptions,
  sidebarCategoryOptions,
  sortOptions,
} from '../data/filterOptions';

export interface CatalogQueryState {
  search: string;
  rawCategories: string[];
  rawBrands: string[];
  selectedCategories: string[];
  selectedBrands: string[];
  selectedConditions: ProductCondition[];
  selectedPriceRanges: PriceRange[];
  sort: ProductSort;
}

const expandCategory = (value: string, categories: Category[]): string[] => {
  const group = sidebarCategoryOptions.find((option) => option.value === value);
  if (group) return group.slugs;
  return categories.some((category) => category.slug === value) ? [value] : [];
};

const expandBrand = (value: string, brands: Brand[]): string[] => {
  const group = sidebarBrandOptions.find((option) => option.value === value);
  if (group) return group.slugs;
  return brands.some((brand) => brand.slug === value) ? [value] : [];
};

export const parseCatalogQuery = (
  params: URLSearchParams,
  categories: Category[],
  brands: Brand[],
  conditions?: Condition[],
): CatalogQueryState => {
  const rawCategories = params.getAll('category').filter((value) => value.length > 0);
  const rawBrands = params.getAll('brand').filter((value) => value.length > 0);
  const selectedCategories = [...new Set(rawCategories.flatMap((value) => expandCategory(value, categories)))];
  const selectedBrands = [...new Set(rawBrands.flatMap((value) => expandBrand(value, brands)))];
  const availableConditions = conditions
    ? conditions.map((condition) => condition.slug)
    : conditionOptions.map((option) => option.value);
  const selectedConditions = availableConditions.filter((condition) =>
    params.getAll('condition').includes(condition),
  );
  const selectedPriceRanges = priceOptions
    .map((option) => option.value)
    .filter((range) => params.getAll('price').includes(range));
  const sort = sortOptions.find((option) => option.value === params.get('sort'))?.value ?? 'featured';

  return {
    search: params.get('q')?.trim() ?? '',
    rawCategories,
    rawBrands,
    selectedCategories,
    selectedBrands,
    selectedConditions,
    selectedPriceRanges,
    sort,
  };
};

export const catalogUrl = (
  params: URLSearchParams,
  key: string,
  value: string | null,
  basePath: string,
): string => {
  const next = new URLSearchParams(params);
  next.delete(key);
  if (value) next.append(key, value);
  const query = next.toString();
  return query ? `${basePath}?${query}` : basePath;
};

export const removeCatalogFilter = (
  params: URLSearchParams,
  key: string,
  value: string,
  basePath: string,
): string => {
  const next = new URLSearchParams(params);
  const remaining = next.getAll(key).filter((item) => item !== value);
  next.delete(key);
  remaining.forEach((item) => next.append(key, item));
  const query = next.toString();
  return query ? `${basePath}?${query}` : basePath;
};
