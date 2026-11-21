<script lang="ts">
  import { CaretRight, Check } from 'phosphor-svelte';
  import type { LibraryArtist } from './library';
  import { isReducedMotion } from './motion';
  import { longPress } from './ui-actions';

  let {
    artists,
    alphabetical,
    selectionMode = false,
    selectedKeys = [],
    onLongPress,
    onSelect,
  }: {
    artists: LibraryArtist[];
    alphabetical: boolean;
    selectionMode?: boolean;
    selectedKeys?: string[];
    onLongPress?: (artist: LibraryArtist) => void;
    onSelect: (artist: LibraryArtist, sourceElement?: HTMLElement) => void;
  } = $props();

  let root: HTMLDivElement;

  function initial(name: string) {
    const normalized = name
      .normalize('NFKC')
      .replace(/[يى]/g, 'ی')
      .replace(/ك/g, 'ک')
      .trim()
      .replace(/^[\s\p{P}\p{S}]+/u, '');
    const first = Array.from(normalized)[0];
    return first && /\p{L}/u.test(first) ? first.toLocaleUpperCase() : '#';
  }

  const groups = $derived.by(() => {
    if (!alphabetical) return [{ letter: '', artists }];
    const result: { letter: string; artists: LibraryArtist[] }[] = [];
    const indexes = new Map<string, number>();
    for (const artist of artists) {
      const letter = initial(artist.name);
      let index = indexes.get(letter);
      if (index === undefined) {
        index = result.length;
        indexes.set(letter, index);
        result.push({ letter, artists: [] });
      }
      result[index].artists.push(artist);
    }
    return result;
  });

  function jump(index: number) {
    const heading = root.querySelectorAll<HTMLElement>('.artist-group-heading')[index];
    heading?.scrollIntoView({ block: 'start', behavior: isReducedMotion() ? 'auto' : 'smooth' });
    heading?.focus({ preventScroll: true });
  }
</script>

<div class="artist-directory" bind:this={root}>
  {#if alphabetical && artists.length >= 40 && groups.length > 1}
    <nav class="artist-alphabet" aria-label="Jump to artist initial">
      {#each groups as group, index (group.letter)}
        <button type="button" aria-label={`Artists beginning with ${group.letter}`} onclick={() => jump(index)}>
          {group.letter}
        </button>
      {/each}
    </nav>
  {/if}
  <div class="artist-list">
    {#each groups as group (group.letter)}
      <section aria-label={group.letter ? `Artists beginning with ${group.letter}` : 'Artists by track count'}>
        {#if group.letter}<h3 class="artist-group-heading" tabindex="-1">{group.letter}</h3>{/if}
        {#each group.artists as artist (artist.name)}
          {@const isSelected = selectionMode && selectedKeys.includes(artist.name)}
          <button
            class="artist-row"
            class:selected={isSelected}
            data-artist-key={artist.name}
            use:longPress={onLongPress ? () => onLongPress(artist) : undefined}
            aria-pressed={selectionMode ? isSelected : undefined}
            onclick={(event) => onSelect(artist, event.currentTarget)}
          >
            <span class="artist-avatar" aria-hidden="true">
              <span class="artist-avatar-letter">{initial(artist.name)}</span>
              {#if isSelected}
                <span class="selection-check" aria-hidden="true"><Check size={11} weight="bold" /></span>
              {/if}
            </span>
            <span class="collection-meta">
              <strong dir="auto">{artist.name}</strong>
              <small>
                {artist.albumCount} {artist.albumCount === 1 ? 'album' : 'albums'} · {artist.trackCount} {artist.trackCount === 1 ? 'song' : 'songs'}
              </small>
            </span>
            {#if !selectionMode}
              <CaretRight size={16} weight="regular" />
            {/if}
          </button>
        {/each}
      </section>
    {/each}
  </div>
</div>

<style>
  .artist-group-heading {
    font-size: 20px;
    font-weight: 300;
    letter-spacing: 0.08em;
    color: var(--mote-text-secondary);
    margin: 24px 0 6px;
    scroll-margin-top: 24px;
  }
  .artist-alphabet {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
    margin-top: 16px;
    padding-block: 8px;
    border-block: 1px solid var(--mote-border);
  }
  .artist-alphabet button {
    min-width: 40px;
    min-height: 40px;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--mote-text-primary);
    font-size: 13px;
  }
  .artist-alphabet button:active {
    background: var(--mote-surface);
  }
  .artist-avatar {
    overflow: hidden;
    border: 1px solid var(--mote-border);
    background: var(--mote-surface);
  }
  .artist-avatar-letter {
    color: var(--mote-text-primary);
    font-size: 18px;
    font-weight: 400;
    line-height: 1;
  }
</style>
