import { fetchFeed } from '@/lib/api/feed';
import { shapeHomeFeed, type FeedItem } from '@/lib/homeFeed';

export type {
  ArcFeedItem,
  FeedArcPayload,
  FeedDisplayMode,
  FeedItem,
  FeedItemType,
  FeedLoreEntryPayload,
  FeedStoryPayload,
  FeedStoryPreview,
  FeedUniversePayload,
  LoreEntryFeedItem,
  ReadingMode,
  StoryFeedItem,
  UniverseFeedItem,
} from '@/lib/homeFeed';

export { shapeHomeFeed } from '@/lib/homeFeed';

export async function getFeed(limit = 24): Promise<FeedItem[]> {
  const data = await fetchFeed(limit);
  return shapeHomeFeed(data);
}
