import type { PageResponse, PageSectionResponse } from '../types';

export type CmsRecord = Record<string, unknown>;

export const asRecord = (value: unknown): CmsRecord | undefined =>
  value !== null && typeof value === 'object' && !Array.isArray(value)
    ? (value as CmsRecord)
    : undefined;

export const cmsText = (content: CmsRecord | undefined, key: string, fallback = ''): string => {
  const value = content?.[key];
  return typeof value === 'string' ? value : fallback;
};

export const cmsBoolean = (
  content: CmsRecord | undefined,
  key: string,
  fallback = false,
): boolean => {
  const value = content?.[key];
  if (typeof value === 'boolean') return value;
  if (typeof value === 'string') {
    if (['true', '1', 'on', 'yes'].includes(value.toLowerCase())) return true;
    if (['false', '0', 'off', 'no', ''].includes(value.toLowerCase())) return false;
  }
  return fallback;
};

export const cmsNumber = (
  content: CmsRecord | undefined,
  key: string,
  fallback: number,
): number => {
  const value = content?.[key];
  return typeof value === 'number' && Number.isFinite(value) ? value : fallback;
};

export const cmsItems = <T extends CmsRecord = CmsRecord>(
  content: CmsRecord | undefined,
  key: string,
): T[] => {
  const value = content?.[key];
  if (!Array.isArray(value)) return [];
  return value.filter((item): item is T => asRecord(item) !== undefined) as T[];
};

export const pageSection = (
  page: PageResponse | null | undefined,
  key: string,
): PageSectionResponse | undefined => page?.sections.find((section) => section.key === key);

export const sectionContent = (
  page: PageResponse | null | undefined,
  key: string,
): CmsRecord | undefined => pageSection(page, key)?.content;

export const orderedSections = (page: PageResponse): PageSectionResponse[] =>
  [...page.sections].sort((a, b) => a.position - b.position || a.id.localeCompare(b.id));
