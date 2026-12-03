/**
 * Flat Publication Categories: each Story Type plus each v1 Feedable Lore Kind.
 * Lore kind ids stay in lockstep with `FEEDABLE_LORE_KINDS` in
 * `apps/api/src/domain/codex/kinds.rs` (and the `kind IN (...)` list in `get_feed`).
 * The list is product data already fixed by the glossary, so the BFF does not
 * serve a second copy.
 */

export const STORY_TYPES = ['short_story', 'chapters', 'comic'] as const;
export type StoryType = (typeof STORY_TYPES)[number];

export const FEEDABLE_LORE_KINDS = [
  'character',
  'side_tale',
  'drama_synopsis',
  'episode',
  'event',
  'creature',
  'place',
  'vehicle',
  'faction',
] as const;
export type FeedableLoreKind = (typeof FEEDABLE_LORE_KINDS)[number];

export type PublicationCategory =
  | { family: 'story'; id: StoryType }
  | { family: 'lore'; id: FeedableLoreKind };

export const PUBLICATION_CATEGORIES: readonly PublicationCategory[] = [
  { family: 'story', id: 'short_story' },
  { family: 'story', id: 'chapters' },
  { family: 'story', id: 'comic' },
  { family: 'lore', id: 'character' },
  { family: 'lore', id: 'side_tale' },
  { family: 'lore', id: 'drama_synopsis' },
  { family: 'lore', id: 'episode' },
  { family: 'lore', id: 'event' },
  { family: 'lore', id: 'creature' },
  { family: 'lore', id: 'place' },
  { family: 'lore', id: 'vehicle' },
  { family: 'lore', id: 'faction' },
];

export function isStoryType(value: string): value is StoryType {
  return (STORY_TYPES as readonly string[]).includes(value);
}

export function isFeedableLoreKind(value: string): value is FeedableLoreKind {
  return (FEEDABLE_LORE_KINDS as readonly string[]).includes(value);
}

export function publicationPickerPath(universeId?: string | null): string {
  return universeId ? `/universe/${encodeURIComponent(universeId)}/create` : '/create';
}

/** Story types open story create. Feedable kinds open lore entry create for one universe. */
export function publicationDestination(
  category: PublicationCategory,
  universeId?: string | null,
): string | null {
  if (category.family === 'story') {
    const type = encodeURIComponent(category.id);
    return universeId
      ? `/universe/${encodeURIComponent(universeId)}/create-story?type=${type}`
      : `/create/story?type=${type}`;
  }
  if (!universeId) return null;
  return `/universe/${encodeURIComponent(universeId)}/create/lore?kind=${encodeURIComponent(category.id)}`;
}
