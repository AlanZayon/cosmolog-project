import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  PUBLICATION_CATEGORIES,
  isFeedableLoreKind,
  isStoryType,
  publicationDestination,
} from './categories.ts';

const V1_FLAT_CATEGORIES: Array<['story' | 'lore', string]> = [
  ['story', 'short_story'],
  ['story', 'chapters'],
  ['story', 'comic'],
  ['lore', 'character'],
  ['lore', 'side_tale'],
  ['lore', 'drama_synopsis'],
  ['lore', 'episode'],
  ['lore', 'event'],
  ['lore', 'creature'],
  ['lore', 'place'],
  ['lore', 'vehicle'],
  ['lore', 'faction'],
];

test('publication categories are the three story types plus the v1 feedable lore kinds, as siblings', () => {
  assert.deepEqual(
    PUBLICATION_CATEGORIES.map((category) => [category.family, category.id]),
    V1_FLAT_CATEGORIES,
  );
});

test('codex-only lore kinds are outside the publication allowlist', () => {
  for (const kind of ['era', 'institution', 'social_class', 'system', 'glossary_term', 'meta_essay', 'custom']) {
    assert.equal(isFeedableLoreKind(kind), false);
    assert.equal(
      PUBLICATION_CATEGORIES.some((category) => category.id === kind),
      false,
    );
  }
  assert.equal(isStoryType('short_story'), true);
  assert.equal(isStoryType('illustrated'), false);
  assert.equal(isFeedableLoreKind('character'), true);
});

test('a story type opens story create, with or without a universe', () => {
  assert.equal(
    publicationDestination({ family: 'story', id: 'short_story' }, null),
    '/create/story?type=short_story',
  );
  assert.equal(
    publicationDestination({ family: 'story', id: 'comic' }, 'uni-1'),
    '/universe/uni-1/create-story?type=comic',
  );
});

test('a feedable lore kind opens lore entry create only when a universe is known', () => {
  assert.equal(publicationDestination({ family: 'lore', id: 'place' }, null), null);
  assert.equal(
    publicationDestination({ family: 'lore', id: 'place' }, 'uni-1'),
    '/universe/uni-1/create/lore?kind=place',
  );
});
