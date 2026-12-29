export const ORDER_REQUEST_COOKIE = 'super_fitness_order_request';

export interface OrderRequestValues {
  customer_name: string;
  email: string;
  phone_country_code: string;
  phone: string;
  notes: string;
}

export interface OrderRequestFlash {
  slug: string;
  values: OrderRequestValues;
  errors: Record<string, string[]>;
}

export const emptyOrderRequestValues = (): OrderRequestValues => ({
  customer_name: '',
  email: '',
  phone_country_code: '+1',
  phone: '',
  notes: '',
});

const text = (value: unknown): string => typeof value === 'string' ? value : '';

/** Only accept the expected, short-lived flash shape before re-populating a form. */
export function parseOrderRequestFlash(value: unknown, slug: string): OrderRequestFlash | null {
  if (!value || typeof value !== 'object') return null;
  const candidate = value as {
    slug?: unknown;
    values?: unknown;
    errors?: unknown;
  };
  if (candidate.slug !== slug || !candidate.values || typeof candidate.values !== 'object') return null;

  const rawValues = candidate.values as Record<string, unknown>;
  const rawErrors = candidate.errors && typeof candidate.errors === 'object'
    ? candidate.errors as Record<string, unknown>
    : {};
  const errors: Record<string, string[]> = {};
  for (const [field, messages] of Object.entries(rawErrors)) {
    if (Array.isArray(messages)) {
      const normalized = messages.filter((message): message is string => typeof message === 'string');
      if (normalized.length > 0) errors[field] = normalized;
    }
  }

  return {
    slug,
    values: {
      customer_name: text(rawValues.customer_name),
      email: text(rawValues.email),
      phone_country_code: text(rawValues.phone_country_code) || '+1',
      phone: text(rawValues.phone),
      notes: text(rawValues.notes),
    },
    errors,
  };
}
