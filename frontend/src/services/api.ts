export const API_ROOT = import.meta.env.PUBLIC_API_URL ?? 'http://127.0.0.1:8000/api/v1';

export class ApiError extends Error {
  constructor(readonly status: number, message: string) {
    super(message);
    this.name = 'ApiError';
  }
}

export const isNetworkFailure = (error: unknown): boolean =>
  error instanceof ApiError && error.status === 0;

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
