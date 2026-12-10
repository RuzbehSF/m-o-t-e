const { test } = require('node:test');
const assert = require('node:assert/strict');
const { Virtualizer } = require('@tanstack/virtual-core');

function makeSongs(count) {
  return Array.from({ length: count }, (_, i) => ({
    id: i + 1000,
    title: `Track ${i + 1}`,
  }));
}

function createVirtualHarness(songs, viewportHeight = 780, overscan = 8) {
  let scrollTop = 0;
  const virtualizer = new Virtualizer({
    count: songs.length,
    getScrollElement: () => ({ clientHeight: viewportHeight, scrollTop }),
    estimateSize: () => 60,
    overscan,
    getItemKey: (index) => songs[index].id,
    observeElementRect: (_instance, cb) => {
      cb({ width: 390, height: viewportHeight });
      return () => {};
    },
    observeElementOffset: (_instance, cb) => {
      cb(scrollTop, false);
      return () => {};
    },
    scrollToFn: () => {},
  });
  virtualizer._willUpdate();
  return {
    virtualizer,
    setScrollTop(nextTop) {
      scrollTop = nextTop;
      virtualizer.scrollOffset = nextTop;
      virtualizer.calculateRange();
    },
  };
}

for (const count of [500, 2000, 10000]) {
  test(`virtualizer renders bounded SongRow count for ${count} songs`, () => {
    const songs = makeSongs(count);
    const { virtualizer, setScrollTop } = createVirtualHarness(songs, 780, 8);

    assert.equal(virtualizer.getTotalSize(), count * 60);
    const initialItems = virtualizer.getVirtualItems();
    assert.ok(initialItems.length > 0 && initialItems.length <= 30, `expected <=30 items, got ${initialItems.length}`);
    assert.equal(initialItems[0].key, songs[0].id);

    setScrollTop(Math.floor((count / 2) * 60));
    const midItems = virtualizer.getVirtualItems();
    assert.ok(midItems.length > 0 && midItems.length <= 32, `expected <=32 mid-scroll items, got ${midItems.length}`);
    assert.equal(midItems[0].key, songs[midItems[0].index].id);
  });
}

test('granular playback key derivation isolates positionMs ticks from track identity', () => {
  const deriveActiveTrackId = (playback) => {
    if (!playback?.hasTrack) return null;
    if (typeof playback.trackId === 'number' && playback.trackId > 0) return playback.trackId;
    if (playback.artworkKey?.startsWith('browser-preview://')) {
      const pid = Number(playback.artworkKey.slice('browser-preview://'.length));
      return Number.isFinite(pid) ? pid : null;
    }
    return null;
  };
  const derivePlaying = (playback) => Boolean(playback?.hasTrack && playback.playing);

  const t1 = { hasTrack: true, trackId: 42, artworkKey: 'content://42', playing: true, positionMs: 1000 };
  const t2 = { hasTrack: true, trackId: 42, artworkKey: 'content://42', playing: true, positionMs: 2000 };

  assert.equal(deriveActiveTrackId(t1), 42);
  assert.equal(deriveActiveTrackId(t2), 42);
  assert.equal(derivePlaying(t1), true);
  assert.equal(derivePlaying(t2), true);

  // Only changing activeTrackId or playing changes row-level signals.
  const t3 = { ...t2, trackId: 43 };
  assert.notEqual(deriveActiveTrackId(t2), deriveActiveTrackId(t3));
});
