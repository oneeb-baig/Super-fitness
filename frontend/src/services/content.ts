import type { GlobalContentResponse, PageResponse } from '../types';
import { ApiError, apiRequest, isNetworkFailure } from './catalog';

const invalidContentResponse = () => new ApiError(502, 'The CMS API returned an invalid response shape.');

const expectPage = (page: PageResponse): PageResponse => {
  if (!page || typeof page !== 'object' || !Array.isArray(page.sections)) throw invalidContentResponse();
  return page;
};

const expectGlobal = (content: GlobalContentResponse): GlobalContentResponse => {
  if (!content || typeof content !== 'object' || !content.document || typeof content.document !== 'object' || Array.isArray(content.document)) {
    throw invalidContentResponse();
  }
  return content;
};

export class ContentService {
  async getPage(slug: string): Promise<PageResponse> {
    return expectPage(await apiRequest<PageResponse>(`/pages/${encodeURIComponent(slug)}`));
  }

  async listPages(): Promise<PageResponse[]> {
    const pages = await apiRequest<PageResponse[]>('/pages');
    if (!Array.isArray(pages)) throw invalidContentResponse();
    return pages.map(expectPage);
  }

  async getGlobal(key: 'header' | 'footer'): Promise<GlobalContentResponse> {
    return expectGlobal(await apiRequest<GlobalContentResponse>(`/global/${key}`));
  }
}

export const isMissingContent = (error: unknown): boolean =>
  error instanceof ApiError && error.status === 404;

export interface RegisteredPageState {
  page: PageResponse | null | undefined;
  fallback: boolean;
}

export const loadRegisteredPage = async (slug: string): Promise<RegisteredPageState> => {
  try {
    return { page: await contentService.getPage(slug), fallback: false };
  } catch (error) {
    if (isMissingContent(error)) return { page: null, fallback: false };
    if (isNetworkFailure(error)) return { page: undefined, fallback: true };
    throw error;
  }
};

export const contentService = new ContentService();
