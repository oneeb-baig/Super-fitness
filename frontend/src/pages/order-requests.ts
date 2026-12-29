import type { APIRoute } from 'astro';

import { API_ROOT } from '../services/api';
import {
  ORDER_REQUEST_COOKIE,
  type OrderRequestValues,
} from '../utils/orderRequest';

const formValue = (form: FormData, key: string): string => {
  const value = form.get(key);
  return typeof value === 'string' ? value : '';
};

const responseRecord = (value: unknown): Record<string, unknown> | null =>
  value && typeof value === 'object' && !Array.isArray(value)
    ? value as Record<string, unknown>
    : null;

export const POST: APIRoute = async ({ request, cookies, redirect }) => {
  let form: FormData;
  try {
    form = await request.formData();
  } catch {
    return redirect('/inventory?order=error', 303);
  }

  const slug = formValue(form, 'product_slug').trim();
  if (!/^[a-zA-Z0-9_-]+$/.test(slug)) {
    return redirect('/inventory?order=error', 303);
  }

  const values: OrderRequestValues = {
    customer_name: formValue(form, 'customer_name'),
    email: formValue(form, 'email'),
    phone_country_code: formValue(form, 'phone_country_code') || '+1',
    phone: formValue(form, 'phone'),
    notes: formValue(form, 'notes'),
  };
  const productId = formValue(form, 'product_id');
  const quantity = Number(formValue(form, 'quantity') || '1');
  const payload: Record<string, unknown> = {
    product_slug: slug,
    customer_name: values.customer_name,
    email: values.email,
    phone_country_code: values.phone_country_code || '+1',
    phone: values.phone,
    notes: values.notes || null,
    website: formValue(form, 'website') || null,
    quantity: Number.isFinite(quantity) ? quantity : 1,
  };
  if (/^\d+$/.test(productId)) payload.product_id = Number(productId);

  const productPath = `/products/${encodeURIComponent(slug)}`;
  const fail = (errors: Record<string, string[]>) => {
    cookies.set(ORDER_REQUEST_COOKIE, {
      slug,
      values,
      errors,
    }, {
      path: '/',
      maxAge: 300,
      httpOnly: true,
      sameSite: 'lax',
      secure: new URL(request.url).protocol === 'https:',
    });
    return redirect(`${productPath}?order=error#order-request`, 303);
  };

  let response: Response;
  try {
    response = await fetch(`${API_ROOT.replace(/\/$/, '')}/orders`, {
      method: 'POST',
      cache: 'no-store',
      headers: {
        Accept: 'application/json',
        'Content-Type': 'application/json',
      },
      body: JSON.stringify(payload),
    });
  } catch {
    return fail({ order_request: ['We could not submit your request right now. Please try again.'] });
  }

  let body: Record<string, unknown> | null = null;
  try {
    body = responseRecord(await response.json());
  } catch {
    body = null;
  }

  if (response.ok) {
    const orderNumber = body?.orderNumber ?? body?.order_number;
    if (typeof orderNumber !== 'string' || orderNumber.length === 0) {
      return fail({ order_request: ['We could not confirm your request. Please try again.'] });
    }
    cookies.delete(ORDER_REQUEST_COOKIE, { path: '/' });
    return redirect(`${productPath}?order=success&order_number=${encodeURIComponent(orderNumber)}#order-request`, 303);
  }

  const errors: Record<string, string[]> = {};
  const rawErrors = responseRecord(body?.errors);
  if (rawErrors) {
    for (const [field, messages] of Object.entries(rawErrors)) {
      if (!Array.isArray(messages)) continue;
      const normalized = messages.filter((message): message is string => typeof message === 'string');
      if (normalized.length > 0) {
        const key = field === 'name' ? 'customer_name' : field;
        errors[key] = normalized;
      }
    }
  }
  if (Object.keys(errors).length === 0) {
    const message = typeof body?.message === 'string' && response.status < 500
      ? body.message
      : 'We could not submit your request right now. Please try again.';
    errors.order_request = [message];
  }
  return fail(errors);
};
