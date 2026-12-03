'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { useParams, useRouter } from 'next/navigation';
import {
  BookOpen,
  Calendar,
  Clapperboard,
  FileText,
  Film,
  MapPin,
  Rocket,
  ScrollText,
  Sparkles,
  User,
  Users,
  Image as ImageIcon,
} from 'lucide-react';
import Header from '@/components/Header';
import { Button } from '@/components/ui/button';
import { useAuth } from '@/hooks/useAuth';
import { useLanguage } from '@/hooks/useLanguage';
import { useToast } from '@/hooks/use-toast';
import { ApiError, getMyUniverses } from '@/lib/api';
import type { ApiUniverse } from '@/lib/api/types';
import type { TranslationKey } from '@/i18n/translations';
import { HOME_FEED_PATH } from '@/lib/homeFeedNav';
import {
  PUBLICATION_CATEGORIES,
  publicationDestination,
  type FeedableLoreKind,
  type PublicationCategory,
  type StoryType,
} from '@/lib/publication/categories';

const STORY_LABEL: Record<StoryType, TranslationKey> = {
  short_story: 'typeLabel.short_story',
  chapters: 'typeLabel.chapters',
  comic: 'typeLabel.comic',
};

const STORY_DESC: Record<StoryType, TranslationKey> = {
  short_story: 'typeDesc.short_story',
  chapters: 'typeDesc.chapters',
  comic: 'typeDesc.comic',
};

const LORE_LABEL: Record<FeedableLoreKind, TranslationKey> = {
  character: 'codex.kind.character',
  side_tale: 'codex.kind.side_tale',
  drama_synopsis: 'codex.kind.drama_synopsis',
  episode: 'codex.kind.episode',
  event: 'codex.kind.event',
  creature: 'codex.kind.creature',
  place: 'codex.kind.place',
  vehicle: 'codex.kind.vehicle',
  faction: 'codex.kind.faction',
};

const LORE_DESC: Record<FeedableLoreKind, TranslationKey> = {
  character: 'publication.desc.character',
  side_tale: 'publication.desc.side_tale',
  drama_synopsis: 'publication.desc.drama_synopsis',
  episode: 'publication.desc.episode',
  event: 'publication.desc.event',
  creature: 'publication.desc.creature',
  place: 'publication.desc.place',
  vehicle: 'publication.desc.vehicle',
  faction: 'publication.desc.faction',
};

function labelKey(category: PublicationCategory): TranslationKey {
  return category.family === 'story' ? STORY_LABEL[category.id] : LORE_LABEL[category.id];
}

function descKey(category: PublicationCategory): TranslationKey {
  return category.family === 'story' ? STORY_DESC[category.id] : LORE_DESC[category.id];
}

function CategoryIcon({ category }: { category: PublicationCategory }) {
  const className = 'h-5 w-5';
  if (category.family === 'story') {
    if (category.id === 'short_story') return <FileText className={className} />;
    if (category.id === 'chapters') return <BookOpen className={className} />;
    return <ImageIcon className={className} />;
  }
  switch (category.id) {
    case 'character':
      return <User className={className} />;
    case 'side_tale':
      return <ScrollText className={className} />;
    case 'drama_synopsis':
      return <Clapperboard className={className} />;
    case 'episode':
      return <Film className={className} />;
    case 'event':
      return <Calendar className={className} />;
    case 'creature':
      return <Sparkles className={className} />;
    case 'place':
      return <MapPin className={className} />;
    case 'vehicle':
      return <Rocket className={className} />;
    case 'faction':
      return <Users className={className} />;
    default:
      return <ScrollText className={className} />;
  }
}

export default function PublicationCategoryPage() {
  const params = useParams<{ id?: string }>();
  const universeId = params.id ?? null;
  const router = useRouter();
  const { user, loading: authLoading } = useAuth();
  const { t } = useLanguage();
  const { toast } = useToast();
  const [universes, setUniverses] = useState<ApiUniverse[]>([]);
  const [loadingUniverses, setLoadingUniverses] = useState(false);
  const [selectedUniverseId, setSelectedUniverseId] = useState('');
  const [pendingLore, setPendingLore] = useState<PublicationCategory | null>(null);

  const backHref = universeId ? `/universe/${universeId}` : HOME_FEED_PATH;

  useEffect(() => {
    if (authLoading) return;
    if (!user) router.push('/login');
  }, [user, authLoading, router]);

  useEffect(() => {
    if (!user || universeId) return;
    let cancelled = false;
    setLoadingUniverses(true);
    getMyUniverses()
      .then((list) => {
        if (!cancelled) setUniverses(list);
      })
      .catch((err: unknown) => {
        if (cancelled) return;
        const message = err instanceof ApiError ? err.message : String(err);
        toast({ title: t('common.error'), description: message, variant: 'destructive' });
      })
      .finally(() => {
        if (!cancelled) setLoadingUniverses(false);
      });
    return () => {
      cancelled = true;
    };
  }, [user, universeId, t, toast]);

  const choose = (category: PublicationCategory) => {
    const href = publicationDestination(category, universeId);
    if (href) {
      setPendingLore(null);
      router.push(href);
      return;
    }
    setPendingLore(category);
  };

  const continueLore = () => {
    if (!pendingLore || pendingLore.family !== 'lore' || !selectedUniverseId) return;
    const href = publicationDestination(pendingLore, selectedUniverseId);
    if (href) router.push(href);
  };

  return (
    <div className="min-h-screen bg-background">
      <Header />
      <main className="container max-w-lg animate-fade-in py-8">
        <div className="mb-6">
          <Button variant="ghost" size="sm" className="-ml-2 h-9 px-2" asChild>
            <Link href={backHref}>{t('common.back')}</Link>
          </Button>
        </div>
        <h1 className="mb-2 font-serif text-2xl font-bold">{t('publication.title')}</h1>
        <p className="mb-6 text-sm text-muted-foreground">{t('publication.choose')}</p>
        <ul className="grid gap-3" aria-label={t('publication.listLabel')}>
          {PUBLICATION_CATEGORIES.map((category, index) => (
            <li key={`${category.family}-${category.id}`} className={index === 3 ? 'mt-4' : undefined}>
              <button
                type="button"
                onClick={() => choose(category)}
                className="flex w-full items-center gap-4 rounded-xl border border-border bg-card p-4 text-left transition-colors hover:border-primary/50 hover:bg-accent"
              >
                <div className="rounded-lg bg-primary/10 p-2 text-primary">
                  <CategoryIcon category={category} />
                </div>
                <div>
                  <p className="text-sm font-semibold">{t(labelKey(category))}</p>
                  <p className="text-xs text-muted-foreground">{t(descKey(category))}</p>
                </div>
              </button>
            </li>
          ))}
        </ul>

        {pendingLore && pendingLore.family === 'lore' ? (
          <div className="mt-6 rounded-xl border border-border bg-card p-4">
            <p className="mb-1 text-sm font-semibold">{t(labelKey(pendingLore))}</p>
            <p className="mb-3 text-sm text-muted-foreground">{t('publication.universeForLore')}</p>
            {loadingUniverses ? (
              <p className="text-sm text-muted-foreground">{t('common.loading')}</p>
            ) : universes.length === 0 ? (
              <div className="space-y-3">
                <p className="text-sm text-muted-foreground">{t('publication.noUniverses')}</p>
                <Button asChild className="gradient-warm text-primary-foreground">
                  <Link href="/universes/create">{t('publication.createUniverse')}</Link>
                </Button>
              </div>
            ) : (
              <div className="space-y-3">
                <label className="block text-sm font-medium text-foreground" htmlFor="publication-universe">
                  {t('story.universe')}
                </label>
                <select
                  id="publication-universe"
                  value={selectedUniverseId}
                  onChange={(e) => setSelectedUniverseId(e.target.value)}
                  className="h-10 w-full rounded-lg border border-input bg-background px-3 text-sm"
                >
                  <option value="">{t('common.none')}</option>
                  {universes.map((universe) => (
                    <option key={universe.id} value={universe.id}>
                      {universe.title}
                    </option>
                  ))}
                </select>
                <Button
                  type="button"
                  className="w-full gradient-warm text-primary-foreground"
                  disabled={!selectedUniverseId}
                  onClick={continueLore}
                >
                  {t('publication.continue')}
                </Button>
              </div>
            )}
          </div>
        ) : null}
      </main>
    </div>
  );
}
