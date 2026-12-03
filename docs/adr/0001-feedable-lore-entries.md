# Feedable Lore Entries as first-class Feed Items

Codex was shipped as a parallel encyclopedia with feed ranking explicitly out of scope. We reversed that for a defined wave of **Lore Kinds**: a published **Lore Entry** of a **Feedable Lore Kind** is a first-class **Feed Item** (`lore_entry`), ranked and shaped like **Story**, not nested under Codex or “Todos” in the create/taxonomy UI.

We rejected stuffing these into `stories.type` — Stories keep `short_story` | `chapters` | `comic` and their reading models; Lore keeps blocks/relations/canon. Create UX uses a flat **Publication Category** picker (Story Types + feedable kinds) that dispatches to the right editor. Maps, timeline, gallery, and non-wave kinds stay Codex-only. v1: SQL `get_feed`, likes/comments + avisos on publish, optional Story link without requiring a Story mirror.

See `GLOSSARY.md`. Supersedes the “Feed ranking changes” backlog line in `docs/universe-codex/PERFECT_WORKS_COVERAGE.md`.

## Considered Options

- **Expand `stories.type`** with character/place/… — rejected: wrong reading model and conflates narrative format with encyclopedia kind.
- **Keep all Codex out of feed** — rejected: product wants feedable kinds as peers of the three Story Types for indication/ranking/display.
- **New Feed Item kind `lore_entry`** (chosen) — preserves both systems; flat UI categories without a domain subtree.
