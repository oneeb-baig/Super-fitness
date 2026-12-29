import { ApiError, apiRequest, isNetworkFailure } from './api';
import { equipmentPhotos } from '../data/mockContent';
import type { Blog } from '../types';

const invalidBlogResponse = () => new ApiError(502, 'The backend API returned an invalid blog response.');

const expectBlog = (value: unknown): Blog => {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw invalidBlogResponse();
  const blog = value as Record<string, unknown>;
  if (
    typeof blog.id !== 'string'
    || typeof blog.title !== 'string'
    || typeof blog.slug !== 'string'
    || typeof blog.image !== 'string'
    || typeof blog.createdAt !== 'string'
    || typeof blog.updatedAt !== 'string'
  ) {
    throw invalidBlogResponse();
  }
  return value as Blog;
};

const previewBlogs = (): Blog[] => equipmentPhotos.map((photo, index) => ({
  id: `preview-${index + 1}`,
  title: photo.title,
  slug: '',
  eyebrow: photo.eyebrow,
  image: photo.image,
  imageAlt: photo.alt,
  body: '',
  createdAt: '',
  updatedAt: '',
}));

export class BlogService {
  async listPublished(): Promise<Blog[]> {
    const value = await apiRequest<unknown>('/blogs');
    if (!Array.isArray(value)) throw invalidBlogResponse();
    return value.map(expectBlog);
  }

  async getPublishedBySlug(slug: string): Promise<Blog | undefined> {
    try {
      return expectBlog(await apiRequest<unknown>(`/blogs/${encodeURIComponent(slug)}`));
    } catch (error) {
      if (error instanceof ApiError && error.status === 404) return undefined;
      throw error;
    }
  }
}

export const blogService = new BlogService();

/** Keep the existing design preview available only when the API is unreachable. */
export const loadPublishedBlogs = async (): Promise<Blog[]> => {
  try {
    return await blogService.listPublished();
  } catch (error) {
    if (isNetworkFailure(error)) {
      return previewBlogs();
    }
    throw error;
  }
};
