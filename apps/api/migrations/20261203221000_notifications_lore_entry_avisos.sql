-- Avisos for published feedable Lore Entries share the story subscription inbox.
-- story_id stays the subject of new_story; lore_entry_id is the subject of new_lore_entry.

ALTER TABLE public.notifications
  ADD COLUMN IF NOT EXISTS lore_entry_id UUID;

ALTER TABLE public.notifications
  ALTER COLUMN story_id DROP NOT NULL;

DO $$
BEGIN
  IF NOT EXISTS (
    SELECT 1
    FROM pg_constraint
    WHERE conname = 'notifications_lore_entry_id_fkey'
  ) THEN
    ALTER TABLE public.notifications
      ADD CONSTRAINT notifications_lore_entry_id_fkey
      FOREIGN KEY (lore_entry_id)
      REFERENCES public.lore_entries(id)
      ON DELETE CASCADE;
  END IF;
END $$;

DO $$
DECLARE
  r record;
BEGIN
  FOR r IN
    SELECT conname
    FROM pg_constraint
    WHERE conrelid = 'public.notifications'::regclass
      AND contype = 'c'
      AND pg_get_constraintdef(oid) ILIKE '%kind%'
  LOOP
    EXECUTE format('ALTER TABLE public.notifications DROP CONSTRAINT %I', r.conname);
  END LOOP;
END $$;

ALTER TABLE public.notifications
  ADD CONSTRAINT notifications_kind_check
  CHECK (kind IN ('new_story', 'new_lore_entry'));

ALTER TABLE public.notifications
  ADD CONSTRAINT notifications_subject_check
  CHECK (
    (kind = 'new_story' AND story_id IS NOT NULL AND lore_entry_id IS NULL)
    OR (kind = 'new_lore_entry' AND lore_entry_id IS NOT NULL AND story_id IS NULL)
  );

CREATE INDEX IF NOT EXISTS idx_notifications_lore_entry_id
  ON public.notifications (lore_entry_id)
  WHERE lore_entry_id IS NOT NULL;
