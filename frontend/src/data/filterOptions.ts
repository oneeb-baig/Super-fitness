import type { PriceRange, ProductCondition, ProductSort } from '../types';
import { mockCatalogTotal } from './mockContent';

export const conditionOptions = [
  { value: 'new', label: 'New', count: 6 },
  { value: 'demo', label: 'Demo', count: 1 },
  { value: 'used', label: 'Used', count: 4 },
  { value: 'as-is', label: 'As-is', count: 1 },
] satisfies { value: ProductCondition; label: string; count: number }[];

export const priceOptions = [
  { value: 'under_5000', label: 'Under $5,000', count: 2 },
  { value: '5000_10000', label: '$5,000–$10,000', count: 6 },
  { value: 'over_10000', label: 'Over $10,000', count: 2 },
  { value: 'call_for_price', label: 'Call for price', count: 1 },
] satisfies { value: PriceRange; label: string; count: number }[];

export const sortOptions = [
  { value: 'featured', label: 'Featured' },
  { value: 'newest', label: 'Newest' },
  { value: 'price_asc', label: 'Price: Low to High' },
  { value: 'price_desc', label: 'Price: High to Low' },
  { value: 'name_asc', label: 'Name: A to Z' },
  { value: 'name_desc', label: 'Name: Z to A' },
] satisfies { value: ProductSort; label: string }[];

export const sidebarCategoryOptions = [
  { label: 'Strength', value: 'strength', count: 4, slugs: ['strength'] },
  { label: 'Cardio', value: 'cardio', count: 2, slugs: ['cardio'] },
  { label: 'Gym Packages', value: 'gym-packages', count: 2, slugs: ['gym-packages'] },
  { label: 'Weights & Racks', value: 'weights-racks', count: 2, slugs: ['weights', 'racks'] },
  { label: 'Rare & Clearance', value: 'rare-clearance', count: 2, slugs: ['rare', 'as-is'] },
] satisfies { label: string; value: string; count: number; slugs: string[] }[];

export const sidebarBrandOptions = [
  { label: 'Life Fitness', value: 'life-fitness', count: 3, slugs: ['life-fitness'] },
  { label: 'Hammer Strength', value: 'hammer-strength', count: 1, slugs: ['hammer-strength'] },
  { label: 'Cybex', value: 'cybex', count: 1, slugs: ['cybex'] },
  { label: 'Freemotion', value: 'freemotion', count: 1, slugs: ['freemotion'] },
  { label: 'Nautilus', value: 'nautilus', count: 1, slugs: ['nautilus'] },
  { label: 'StairMaster', value: 'stairmaster', count: 1, slugs: ['stairmaster'] },
  { label: 'Technogym', value: 'technogym', count: 1, slugs: ['technogym'] },
  { label: 'Other brands', value: 'other-brands', count: 2, slugs: ['weights', 'racks'] },
] satisfies { label: string; value: string; count: number; slugs: string[] }[];

export const allFloorStockCount = mockCatalogTotal;
