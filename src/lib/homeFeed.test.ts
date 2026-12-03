import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { shapeHomeFeed } from './homeFeed.ts';

const loreRow = {
  id: 'entry-1',
  type: 'lore_entry',
  ranking_score: 4.2,
  payload: {
    id: 'entry-1',
    kind: 'character',
    slug: 'ada',
    title: 'Ada',
    summary: 'Navigator of the harbor',
    coverImageUrl: 'https://cdn.example/ada.png',
    author: { id: 'user-1', username: 'harbor', avatarUrl: null },
    universe: { id: 'uni-1', title: 'Harbor Codex', coverImageUrl: null },
    createdAt: '2026-12-03T00:00:00Z',
  },
};

describe('home feed lore entries', () => {
  it('keeps a lore_entry with title, kind, summary, and cover', () => {
    const items = shapeHomeFeed([loreRow]);

    assert.equal(items.length, 1);
    assert.equal(items[0]?.type, 'lore_entry');
    if (items[0]?.type !== 'lore_entry') return;
    assert.equal(items[0].id, 'entry-1');
    assert.equal(items[0].payload.title, 'Ada');
    assert.equal(items[0].payload.kind, 'character');
    assert.equal(items[0].payload.summary, 'Navigator of the harbor');
    assert.equal(items[0].payload.coverImageUrl, 'https://cdn.example/ada.png');
    assert.equal(items[0].payload.slug, 'ada');
    assert.equal(items[0].payload.universe.title, 'Harbor Codex');
  });

  it('keeps lore feed_display_mode when the payload includes it', () => {
    const items = shapeHomeFeed([
      {
        ...loreRow,
        payload: { ...loreRow.payload, feedDisplayMode: 'cover' },
      },
    ]);

    assert.equal(items[0]?.type, 'lore_entry');
    if (items[0]?.type !== 'lore_entry') return;
    assert.equal(items[0].payload.feedDisplayMode, 'cover');
  });

  it('keeps lore entries as primary feed content and still caps discovery rows', () => {
    const lore = (id: string) => ({
      ...loreRow,
      id,
      payload: { ...loreRow.payload, id },
    });
    const universe = (id: string) => ({
      id,
      type: 'universe',
      ranking_score: 1,
      payload: { id, title: id, tagline: '', coverImageUrl: null, storyCount: 0, arcCount: 0 },
    });

    const afterTwoUniverses = shapeHomeFeed([universe('u1'), universe('u2'), lore('entry-9')]);
    assert.deepEqual(
      afterTwoUniverses.map((item) => item.id),
      ['u1', 'u2', 'entry-9'],
    );

    const threeLore = shapeHomeFeed([lore('a'), lore('b'), lore('c')]);
    assert.deepEqual(
      threeLore.map((item) => item.id),
      ['a', 'b', 'c'],
    );

    const threeUniverses = shapeHomeFeed([universe('u1'), universe('u2'), universe('u3')]);
    assert.deepEqual(
      threeUniverses.map((item) => item.id),
      ['u1', 'u2'],
    );
  });
});
