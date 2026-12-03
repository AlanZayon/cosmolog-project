'use client';

import { useEffect, useState } from 'react';
import Link from 'next/link';
import { useParams, useRouter, useSearchParams } from 'next/navigation';
import Header from '@/components/Header';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { useAuth } from '@/hooks/useAuth';
import { useCodexUniverse } from '@/hooks/useCodexUniverse';
import { useLanguage } from '@/hooks/useLanguage';
import { useToast } from '@/hooks/use-toast';
import { ApiError, createLoreEntry } from '@/lib/api';
import { entryPagePath, slugifyTitle } from '@/lib/codex/sections';
import type { TranslationKey } from '@/i18n/translations';
import {
  isFeedableLoreKind,
  publicationPickerPath,
  type FeedableLoreKind,
} from '@/lib/publication/categories';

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

export default function CreateLoreEntryPage() {
  const params = useParams<{ id: string }>();
  const universeId = params.id;
  const searchParams = useSearchParams();
  const kindParam = searchParams.get('kind') ?? '';
  const kind = isFeedableLoreKind(kindParam) ? kindParam : null;
  const router = useRouter();
  const { user, loading: authLoading } = useAuth();
  const { t } = useLanguage();
  const { toast } = useToast();
  const { universe, loading: universeLoading, isOwner } = useCodexUniverse(universeId);
  const owner = isOwner(user?.id);
  const pickerHref = publicationPickerPath(universeId);

  const [title, setTitle] = useState('');
  const [slug, setSlug] = useState('');
  const [summary, setSummary] = useState('');
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (authLoading) return;
    if (!user) router.push('/login');
  }, [user, authLoading, router]);

  const submit = async () => {
    if (!universeId || !kind || !title.trim() || !owner) return;
    setSaving(true);
    try {
      const nextSlug = (slug.trim() || slugifyTitle(title)).replace(/[^a-z0-9-]/g, '-');
      const created = await createLoreEntry(universeId, {
        kind,
        slug: nextSlug,
        title: title.trim(),
        summary: summary.trim() || null,
        publish_state: 'draft',
      });
      router.push(entryPagePath(universeId, created.slug));
    } catch (err) {
      const message = err instanceof ApiError ? err.message : String(err);
      toast({ title: t('common.error'), description: message, variant: 'destructive' });
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="min-h-screen bg-background">
      <Header />
      <main className="container max-w-lg animate-fade-in py-8">
        <div className="mb-6">
          <Button variant="ghost" size="sm" className="-ml-2 h-9 px-2" asChild>
            <Link href={pickerHref}>{t('common.back')}</Link>
          </Button>
        </div>

        {!kind ? (
          <div className="space-y-3">
            <h1 className="font-serif text-2xl font-bold">{t('publication.title')}</h1>
            <p className="text-sm text-muted-foreground">{t('publication.invalidCategory')}</p>
          </div>
        ) : universeLoading || authLoading || !user ? (
          <p className="text-sm text-muted-foreground">{t('common.loading')}</p>
        ) : !universe ? (
          <p className="text-sm text-muted-foreground">{t('publication.universeMissing')}</p>
        ) : !owner ? (
          <div className="space-y-3">
            <h1 className="font-serif text-2xl font-bold">{t(LORE_LABEL[kind])}</h1>
            <p className="text-sm text-muted-foreground">{t('publication.notOwner')}</p>
          </div>
        ) : (
          <div className="space-y-4">
            <div>
              <p className="text-xs text-muted-foreground">{t('publication.title')}</p>
              <h1 className="font-serif text-2xl font-bold">{t(LORE_LABEL[kind])}</h1>
            </div>
            <p className="text-sm text-muted-foreground">{t('publication.draftHint')}</p>
            <div>
              <label className="text-sm font-medium" htmlFor="lore-title">{t('codex.entryTitle')}</label>
              <Input
                id="lore-title"
                value={title}
                onChange={(e) => {
                  setTitle(e.target.value);
                  if (!slug) setSlug(slugifyTitle(e.target.value));
                }}
              />
            </div>
            <div>
              <label className="text-sm font-medium" htmlFor="lore-slug">{t('codex.entrySlug')}</label>
              <Input
                id="lore-slug"
                value={slug}
                onChange={(e) => setSlug(e.target.value)}
                placeholder="my-entry"
              />
            </div>
            <div>
              <label className="text-sm font-medium" htmlFor="lore-summary">{t('codex.entrySummary')}</label>
              <Textarea
                id="lore-summary"
                value={summary}
                onChange={(e) => setSummary(e.target.value)}
                rows={3}
              />
            </div>
            <Button
              type="button"
              className="w-full gradient-warm text-primary-foreground"
              disabled={saving || !title.trim()}
              onClick={() => void submit()}
            >
              {saving ? t('common.creating') : t('publication.loreSubmit')}
            </Button>
          </div>
        )}
      </main>
    </div>
  );
}
