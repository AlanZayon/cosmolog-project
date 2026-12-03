'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { Badge } from '@/components/ui/badge';
import { feedCardArticleClasses } from '@/components/feed/feedCardArticleClasses';
import { FeedClampScope, FeedClampToggle } from '@/components/feed/FeedClampedDescription';
import ProfileAuthorLink from '@/components/ProfileAuthorLink';
import { useLanguage } from '@/hooks/useLanguage';
import { KIND_LABEL_KEYS, entryPagePath, isLoreEntryKind } from '@/lib/codex/sections';
import type { FeedLoreEntryPayload } from '@/lib/feed';
import { loreFeedCardView } from '@/lib/loreFeedCard';

interface LoreEntryFeedCardProps {
  entry: FeedLoreEntryPayload;
}

export default function LoreEntryFeedCard({ entry }: LoreEntryFeedCardProps) {
  const { t, tf } = useLanguage();
  const router = useRouter();
  const view = loreFeedCardView(entry);
  const href = entryPagePath(entry.universe.id, entry.slug);
  const openLabel = tf('feed.openLoreEntry', { title: entry.title });
  const kindLabel = isLoreEntryKind(entry.kind) ? t(KIND_LABEL_KEYS[entry.kind]) : entry.kind;

  const openEntry = () => router.push(href);

  return (
    <article className={feedCardArticleClasses} data-feed-item="lore_entry" data-feed-display-mode={view.mode}>
      {view.coverHeroUrl ? (
        <Link
          href={href}
          aria-label={openLabel}
          className="block outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2"
        >
          <div className="aspect-[16/10] overflow-hidden border-b border-border bg-muted">
            <img src={view.coverHeroUrl} alt="" className="h-full w-full object-cover" />
          </div>
        </Link>
      ) : null}

      <div className="p-5">
        <div className="mb-3 flex flex-wrap items-center gap-2">
          <Badge variant="outline">{kindLabel}</Badge>
          <Badge variant="secondary">{entry.universe.title}</Badge>
        </div>

        <div className="flex items-start gap-3">
          {view.coverThumbUrl ? (
            <Link
              href={href}
              aria-label={openLabel}
              className="shrink-0 rounded-md outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              <img
                src={view.coverThumbUrl}
                alt=""
                className="h-20 w-16 rounded-md border border-border object-cover"
              />
            </Link>
          ) : null}
          <h2 className="min-w-0 text-2xl font-semibold font-serif leading-tight">
            <Link
              href={href}
              className="outline-none hover:text-primary focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2"
            >
              {entry.title}
            </Link>
          </h2>
        </div>
      </div>

      <p className="px-5 -mt-1 text-sm text-muted-foreground">
        {t('common.by')}{' '}
        <ProfileAuthorLink
          username={entry.author.username}
          className="font-normal text-muted-foreground"
        />
      </p>

      {view.summary ? (
        <div className="px-5 pb-5 pt-4">
          <FeedClampScope
            text={view.summary}
            className="mt-0"
            textClassName="text-base leading-relaxed text-foreground/90"
            onTextActivate={openEntry}
          >
            <div className="relative z-[2] mt-4 flex justify-end">
              <FeedClampToggle className="hidden max-md:inline-flex shrink-0" />
            </div>
          </FeedClampScope>
        </div>
      ) : (
        <div className="pb-5" />
      )}
    </article>
  );
}
