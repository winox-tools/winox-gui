<script>
  import { t } from '../i18n.svelte.js';
  import { basename, bytes, number } from '../format.js';

  let { scope, summary, busy, atRoot, selectedPath, selectTile } = $props();
  const palettes = [
    '#59483d',
    '#4b5148',
    '#50464c',
    '#404d51',
    '#545042',
    '#534543',
  ];
  const mapped = $derived(
    scope.tiles.reduce((sum, tile) => sum + tile.bytes, 0),
  );
  const wholeDisk = $derived(
    atRoot && summary.total_bytes > 0 && mapped <= summary.used_bytes,
  );
  const mapFraction = $derived(wholeDisk ? mapped / summary.total_bytes : 1);
</script>

<div id="map-panel">
  <div class="map-heading">
    <span>{t('map')}</span><span>
      {bytes(mapped)}{wholeDisk
        ? ' · ' + t('free') + ' ' + bytes(summary.free_bytes)
        : ''}
    </span>
  </div>
  <div id="disk-map">
    {#each scope.tiles as tile, index}
      {const label = $derived(
        tile.row
          ? basename(tile.row.path)
          : t('itemCount', { count: number.format(tile.count) }),
      )}
      <button
        class={[
          'tile',
          { chosen: selectedPath && tile.row?.path === selectedPath },
        ]}
        style:left={tile.x * mapFraction * 100 + '%'}
        style:top={tile.y * 100 + '%'}
        style:width={tile.width * mapFraction * 100 + '%'}
        style:height={tile.height * 100 + '%'}
        style:--tile={palettes[index % palettes.length]}
        title={(tile.row?.path ?? label) + ' · ' + bytes(tile.bytes)}
        aria-label={label + ' · ' + bytes(tile.bytes)}
        onclick={() => selectTile(tile.row)}
        disabled={!tile.row || busy}
      >
        {tile.width * mapFraction > 0.06 && tile.height > 0.11 ? label : ''}
      </button>
    {/each}
    {#if wholeDisk}
      {const used = $derived(summary.used_bytes / summary.total_bytes)}
      {#if used > mapFraction}
        <span
          class="capacity other"
          style:left={mapFraction * 100 + '%'}
          style:width={(used - mapFraction) * 100 + '%'}
          title={t('otherUsed') + ' · ' + bytes(summary.used_bytes - mapped)}
        >
          {t('other')}
        </span>
      {/if}
      {#if used < 1}
        <span
          class="capacity free"
          style:left={used * 100 + '%'}
          style:width={(1 - used) * 100 + '%'}
          title={t('free') + ' · ' + bytes(summary.free_bytes)}
        >
          {t('free')}
        </span>
      {/if}
    {/if}
  </div>
</div>

<style>
  #map-panel {
    flex: 0 0 35%;
    min-height: 105px;
    display: flex;
    flex-direction: column;
    padding-bottom: 10px;
  }

  .map-heading {
    padding: 8px 0 6px;
    color: var(--muted);
    display: flex;
    justify-content: space-between;
  }

  #disk-map {
    position: relative;
    flex: 1;
    background: #242323;
    border: 1px solid var(--line);
    overflow: hidden;
  }

  .tile {
    position: absolute;
    text-align: left;
    padding: 4px;
    overflow: hidden;
    background: var(--tile);
    color: #f3ece7;
    border: 1px solid #222;
    border-radius: 0;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-size: 12px;
  }

  .tile:hover:not(:disabled) {
    background: var(--tile);
    filter: brightness(1.2);
  }

  .tile:disabled {
    opacity: 1;
  }

  .tile.chosen {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
    z-index: 1;
  }

  .capacity {
    position: absolute;
    inset-block: 0;
    padding: 4px;
    background: #303030;
    color: var(--muted);
    font-size: 12px;
    overflow: hidden;
    white-space: nowrap;
    border-left: 1px solid #222;
  }

  .capacity.other {
    background: #49443e;
  }
</style>
