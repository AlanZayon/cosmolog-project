# Cosmolog

Shared product language for Cosmolog’s narrative publishing, encyclopedia, and feed.

## Content hierarchy

**Universe**:
The top-level creative world owned by an author. Holds **Arcs**, **Stories**, and the **Codex**.
_Avoid_: world, project, franchise

**Arc**:
A shelf or saga grouping inside a **Universe**. Stories may belong to an Arc; it is not a wiki.
_Avoid_: season, series (when meaning the whole Universe)

**Story**:
A narrative work in a **Universe**, optionally under an **Arc**. Its format is a **Story Type**.
_Avoid_: post, article, entry (use **Lore Entry** for Codex)

**Story Type**:
How a **Story** is authored and read: `short_story`, `chapters`, or `comic`.
_Avoid_: category (in domain talk), format (ok in UI copy only)

## Codex

**Codex**:
The encyclopedia mode of a **Universe** (lore, timeline, maps, gallery, TOC), parallel to Stories — not a child of Story.
_Avoid_: wiki-as-Arc, lore-as-Story-Type

**Lore Entry**:
A single Codex document with a **Lore Kind**, publish state, and optional links to Stories or other entries.
_Avoid_: story, page, article

**Lore Kind**:
The taxonomic type of a **Lore Entry** (e.g. `character`, `place`, `side_tale`). Distinct from **Story Type**.
_Avoid_: story type, category (prefer this term in domain docs)

**Feedable Lore Kind**:
A **Lore Kind** whose published **Lore Entries** are first-class **Feed Items**. v1 wave: `character`, `side_tale`, `drama_synopsis`, `episode`, `event`, `creature`, `place`, `vehicle`, `faction`. Other kinds stay Codex-only until elevated.
_Avoid_: secondary category, Codex subtree

## Feed

**Feed Item**:
A ranked unit in the home feed. Kinds: `story`, `arc`, `universe`, `lore_entry`.
_Avoid_: post, card (UI only), category

**Publication Category**:
UI-facing flat choice when creating content: each **Story Type** plus each **Feedable Lore Kind**, as siblings. Not a domain parent of either system.
_Avoid_: Codex (as parent), Todos/Tudo (filter-only, not a taxonomy node)
