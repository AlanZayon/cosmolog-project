import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { loreFeedCardView } from './loreFeedCard.ts';

const entry = {
  summary: 'Navigator of the harbor',
  coverImageUrl: 'https://cdn.example/ada.png',
};

describe('lore feed card', () => {
  it('previews the summary and keeps the cover as a thumbnail', () => {
    const view = loreFeedCardView({ ...entry, feedDisplayMode: 'preview' });

    assert.equal(view.mode, 'preview');
    assert.equal(view.summary, 'Navigator of the harbor');
    assert.equal(view.coverHeroUrl, null);
    assert.equal(view.coverThumbUrl, 'https://cdn.example/ada.png');
  });

  it('uses the cover as the hero in cover mode and still keeps the summary', () => {
    const view = loreFeedCardView({ ...entry, feedDisplayMode: 'cover' });

    assert.equal(view.mode, 'cover');
    assert.equal(view.summary, 'Navigator of the harbor');
    assert.equal(view.coverHeroUrl, 'https://cdn.example/ada.png');
    assert.equal(view.coverThumbUrl, null);
  });

  it('omits a blank summary and falls back to preview when cover mode has no art', () => {
    const blank = loreFeedCardView({
      summary: '   ',
      coverImageUrl: null,
      feedDisplayMode: 'cover',
    });

    assert.equal(blank.mode, 'preview');
    assert.equal(blank.summary, null);
    assert.equal(blank.coverHeroUrl, null);
    assert.equal(blank.coverThumbUrl, null);

    const unset = loreFeedCardView({ ...entry, feedDisplayMode: undefined });
    assert.equal(unset.mode, 'preview');
  });
});
