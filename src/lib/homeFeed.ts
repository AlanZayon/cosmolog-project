export type FeedItemType = 'story' | 'arc' | 'universe' | 'lore_entry';

export type FeedDisplayMode = 'preview' | 'cover';

export type ReadingMode = 'vertical' | 'horizontal' | 'both';

export interface FeedStoryPreview {
  kind: 'text' | 'image';
  text: string | null;
  imageUrl: string | null;
}

export interface FeedStoryPayload {
  id: string;
  title: string;
  description: string | null;
  storyType: string;
  coverImageUrl: string | null;
  feedDisplayMode?: FeedDisplayMode;
  readingMode?: ReadingMode;
  previewImageUrls?: string[];
  author: {
    id: string;
    username: string;
    avatarUrl: string | null;
  };
  universe: {
    id: string;
    title: string;
    coverImageUrl: string | null;
  } | null;
  arc: {
    id: string;
    name: string;
    type: string;
  } | null;
  preview: FeedStoryPreview;
  stats: {
    likes: number;
    comments: number;
  };
  createdAt: string;
}

export interface FeedArcPayload {
  id: string;
  name: string;
  description: string | null;
  arcType: string;
  coverImageUrl: string | null;
  storyCount: number;
  universe: {
    id: string;
    title: string;
    coverImageUrl: string | null;
  };
  stories: Array<{
    id: string;
    title: string;
    storyType: string;
    coverImageUrl: string | null;
    author: {
      username: string;
      avatarUrl: string | null;
    };
  }>;
}

export interface FeedUniversePayload {
  id: string;
  title: string;
  tagline: string;
  coverImageUrl: string | null;
  storyCount: number;
  arcCount: number;
}

export interface FeedLoreEntryPayload {
  id: string;
  kind: string;
  slug: string;
  title: string;
  summary: string | null;
  coverImageUrl: string | null;
  feedDisplayMode?: FeedDisplayMode;
  author: {
    id: string;
    username: string;
    avatarUrl: string | null;
  };
  universe: {
    id: string;
    title: string;
    coverImageUrl: string | null;
  };
  createdAt: string;
}

export type StoryFeedItem = {
  id: string;
  type: 'story';
  rankingScore: number;
  payload: FeedStoryPayload;
};

export type ArcFeedItem = {
  id: string;
  type: 'arc';
  rankingScore: number;
  payload: FeedArcPayload;
};

export type UniverseFeedItem = {
  id: string;
  type: 'universe';
  rankingScore: number;
  payload: FeedUniversePayload;
};

export type LoreEntryFeedItem = {
  id: string;
  type: 'lore_entry';
  rankingScore: number;
  payload: FeedLoreEntryPayload;
};

export type FeedItem = StoryFeedItem | ArcFeedItem | UniverseFeedItem | LoreEntryFeedItem;

function asRecord(value: unknown): Record<string, unknown> | null {
  if (value && typeof value === 'object' && !Array.isArray(value)) {
    return value as Record<string, unknown>;
  }
  return null;
}

function asString(value: unknown): string | null {
  return typeof value === 'string' ? value : null;
}

function asNullableString(value: unknown): string | null {
  if (value == null) return null;
  return asString(value);
}

function feedDisplayMode(value: unknown): FeedDisplayMode | undefined {
  return value === 'preview' || value === 'cover' ? value : undefined;
}

function lorePayload(raw: unknown): FeedLoreEntryPayload | null {
  const payload = asRecord(raw);
  if (!payload) return null;

  const id = asString(payload.id);
  const kind = asString(payload.kind);
  const slug = asString(payload.slug);
  const title = asString(payload.title);
  const author = asRecord(payload.author);
  const universe = asRecord(payload.universe);
  const authorId = author ? asString(author.id) : null;
  const username = author ? asString(author.username) : null;
  const universeId = universe ? asString(universe.id) : null;
  const universeTitle = universe ? asString(universe.title) : null;
  if (!id || !kind || !slug || !title || !authorId || !username || !universeId || !universeTitle) {
    return null;
  }

  const mode = feedDisplayMode(payload.feedDisplayMode);
  return {
    id,
    kind,
    slug,
    title,
    summary: asNullableString(payload.summary),
    coverImageUrl: asNullableString(payload.coverImageUrl),
    ...(mode ? { feedDisplayMode: mode } : {}),
    author: {
      id: authorId,
      username,
      avatarUrl: asNullableString(author?.avatarUrl),
    },
    universe: {
      id: universeId,
      title: universeTitle,
      coverImageUrl: asNullableString(universe?.coverImageUrl),
    },
    createdAt: asString(payload.createdAt) ?? '',
  };
}

function normalizeFeed(items: unknown[]): FeedItem[] {
  const normalized: FeedItem[] = [];

  for (const value of items) {
    const row = asRecord(value);
    if (!row) continue;
    const id = asString(row.id);
    const type = asString(row.type);
    const rankingScore = row.ranking_score;
    if (!id || !type || typeof rankingScore !== 'number') continue;

    if (type === 'story') {
      normalized.push({
        id,
        type: 'story',
        rankingScore,
        payload: row.payload as FeedStoryPayload,
      });
      continue;
    }

    if (type === 'arc') {
      normalized.push({
        id,
        type: 'arc',
        rankingScore,
        payload: row.payload as FeedArcPayload,
      });
      continue;
    }

    if (type === 'universe') {
      normalized.push({
        id,
        type: 'universe',
        rankingScore,
        payload: row.payload as FeedUniversePayload,
      });
      continue;
    }

    if (type === 'lore_entry') {
      const payload = lorePayload(row.payload);
      if (!payload) continue;
      normalized.push({
        id,
        type: 'lore_entry',
        rankingScore,
        payload,
      });
    }
  }

  return normalized;
}

function isPrimaryFeedItem(item: FeedItem) {
  return item.type === 'story' || item.type === 'lore_entry';
}

/** Arcs and universes stay on the discovery cap. Stories and lore entries do not. */
function enforceStoryPriority(items: FeedItem[]) {
  const result: FeedItem[] = [];
  let consecutiveDiscovery = 0;

  for (const item of items) {
    if (!isPrimaryFeedItem(item) && consecutiveDiscovery >= 2) continue;
    result.push(item);
    consecutiveDiscovery = isPrimaryFeedItem(item) ? 0 : consecutiveDiscovery + 1;
  }

  return result;
}

/** Map a `/feed` JSON array into home-feed items. */
export function shapeHomeFeed(rows: unknown): FeedItem[] {
  if (!Array.isArray(rows)) return [];
  return enforceStoryPriority(normalizeFeed(rows));
}
