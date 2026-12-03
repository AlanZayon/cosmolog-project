export type LoreFeedCardView = {
  mode: 'preview' | 'cover';
  summary: string | null;
  coverHeroUrl: string | null;
  coverThumbUrl: string | null;
};

function trimmed(value: string | null | undefined): string | null {
  const text = value?.trim();
  return text ? text : null;
}

/**
 * Preview shows the summary, with the cover as a thumbnail.
 * Cover mode uses the cover as the hero and still keeps the summary.
 * Cover mode without art falls back to preview. This is not chapter or comic paging.
 */
export function loreFeedCardView(entry: {
  summary: string | null;
  coverImageUrl: string | null;
  feedDisplayMode?: 'preview' | 'cover' | null;
}): LoreFeedCardView {
  const summary = trimmed(entry.summary);
  const cover = trimmed(entry.coverImageUrl);
  if (entry.feedDisplayMode === 'cover' && cover) {
    return {
      mode: 'cover',
      summary,
      coverHeroUrl: cover,
      coverThumbUrl: null,
    };
  }
  return {
    mode: 'preview',
    summary,
    coverHeroUrl: null,
    coverThumbUrl: cover,
  };
}
