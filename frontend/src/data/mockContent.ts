import { mockProducts } from './mockCatalog';

export const mockCatalogTotal = mockProducts.length;

export const showroomStats = [
  { value: '170,000 sq. ft.', label: 'Showroom' },
  { value: '549', label: 'Active listings' },
  { value: '78% ready to ship', label: 'New & demo stock' },
  { value: '10+ years', label: 'In business' },
] as const;

export const homeHeroContent = {
  location: 'Burlington, NC • 170,000 sq. ft. warehouse',
  desktopLocation: 'Burlington, NC · 170,000 sq. ft. warehouse',
  liveFeed: 'LIVE VIDEO FEED · 170,000 SQ. FT. SHOWROOM',
  copyLines: [
    'Name-brand new, demo, and pre-owned commercial',
    "equipment. If you see it in the video, it's sitting in our",
    'Burlington warehouse right now',
  ],
  onScreen: 'Rubber dumbbells, 5 to 100 lb',
  onScreenPrice: '$3,999',
};

export const homeQuickActions = [
  { title: 'SHOP EQUIPMENT', subtitle: '549 listings on the floor', href: '/inventory', border: 'yellow' },
  { title: 'SHIPPING QUOTE', subtitle: 'Delivered anywhere in the US', href: '/#delivery', border: 'red' },
  { title: 'SELL EQUIPMENT', subtitle: 'We buy used gym equipment', href: '/#sell', border: 'yellow' },
  { title: 'CONTACT US', subtitle: 'Bryce · Steven · Mon-Fri 9-5', href: '/#contact', border: 'red' },
] as const;

export const homeCategoryChips = [
  { label: 'All Floor Stock', slug: null, count: 549 },
  { label: 'Strength', slug: 'strength', count: 4 },
  { label: 'Cardio', slug: 'cardio', count: 2 },
  { label: 'Gym Packages', slug: 'gym-packages', count: 2 },
  { label: 'Weights', slug: 'weights', count: 1 },
  { label: 'Racks and Benches', slug: 'racks', count: 1 },
  { label: 'As-Is Equipment', slug: 'as-is', count: 1 },
  { label: 'Miscellaneous', slug: 'rare', count: 1 },
] as const;

export const homePreviewFilters = [
  { label: 'NEW', key: 'condition', value: 'new' },
  { label: '$5,000–$10,000', key: 'price', value: '5000_10000' },
] as const;

export const homeArrivalSlugs = [
  'stairmaster-4g',
  'hammer-strength-super-squat-press',
  'freemotion-i109b-incline-trainer',
  'life-fitness-insignia-leg-press',
] as const;

export const equipmentPhotos = [
  {
    image: '/images/photos/fit-club-vegas.webp',
    alt: 'Inside Fit Club Vegas-Henderson retro powerhouse',
    eyebrow: 'Gym tour',
    title: 'Inside Fit Club Vegas-Henderson: Ryan Diaz’s 10,000 sq. ft. retro powerhouse',
  },
  {
    image: '/images/photos/alphaland.webp',
    alt: 'Christian Guzman upgrades Alphaland gym equipment',
    eyebrow: 'Gym tour',
    title: 'Behind the scenes: Christian Guzman upgrades Alphaland',
  },
  {
    image: '/images/photos/muscle-beach.webp',
    alt: 'Touring Muscle Beach Miami gym equipment event',
    eyebrow: 'Gym tour',
    title: 'Touring Muscle Beach Miami',
  },
] as const;
