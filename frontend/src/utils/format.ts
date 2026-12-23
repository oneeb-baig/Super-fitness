import type { Currency, ProductCondition } from '../types';

export const formatCurrency = (value: number, currency: Currency = 'USD'): string =>
  new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency,
    minimumFractionDigits: 0,
    maximumFractionDigits: 0,
  }).format(value);

export const formatCondition = (condition: ProductCondition): string => {
  const labels: Record<ProductCondition, string> = {
    new: 'New',
    used: 'Used',
    demo: 'Demo',
    'as-is': 'As-is',
  };

  return labels[condition];
};
