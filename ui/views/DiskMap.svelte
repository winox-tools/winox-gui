<script>
  import { t } from '../i18n.svelte.js';
  import { layoutDiskMap } from '../model/disk-map.js';
  import { basename, bytes, number } from '../format.js';

  let { scope, summary, busy, atRoot, selectedPath, selectTile, contextMenu } = $props();
  let canvas = $state();
  let width = $state(0);
  let height = $state(0);
  let hovered = $state(-1);
  let activeGroup = $state(null);
  const mapped = $derived(scope.tiles.reduce((sum, tile) => sum + tile.bytes, 0));
  const wholeDisk = $derived(
    atRoot && summary.total_bytes > 0 && mapped <= summary.used_bytes,
  );
  const mapFraction = $derived(wholeDisk ? mapped / summary.total_bytes : 1);
  const active = $derived(scope.tiles[hovered]);
  const layout = $derived(layoutDiskMap(scope, width * mapFraction, height));

  $effect(() => {
    scope;
    clearHover();
  });

  function label(tile) {
    return tile.row
      ? basename(tile.row.path)
      : t('itemCount', { count: number.format(tile.count) });
  }

  $effect(() => {
    if (!canvas || !width || !height) return;
    const scale = window.devicePixelRatio || 1;
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(height * scale);
    const ctx = canvas.getContext('2d');
    ctx.scale(scale, scale);
    ctx.font = '12px Segoe UI';
    ctx.textBaseline = 'top';

    ctx.fillStyle = '#30302e';
    for (const { x, y, w, h } of layout.groups) ctx.fillRect(x, y, w, h);

    for (const [index, tile] of scope.tiles.entries()) {
      const { x, y, w, h } = layout.tiles[index];
      if (w <= 0 || h <= 0) continue;
      const lightness = tile.row ? 30 + (index % 5) * 2 : 27;
      ctx.fillStyle = `hsl(35 5% ${lightness - 8}%)`;
      ctx.fillRect(x, y, w, h);
      if (w >= 65 && h >= 22) {
        ctx.save();
        ctx.beginPath();
        ctx.rect(x + 4, y, w - 8, h);
        ctx.clip();
        ctx.fillStyle = '#f3ece7';
        ctx.fillText(label(tile), x + 5, y + 5);
        ctx.restore();
      }
    }
    for (const { x, y, w, h, headerHeight, path, start, size } of layout.groups) {
      ctx.strokeStyle = '#454440';
      ctx.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1);
      ctx.fillStyle = '#ddd5c8';
      ctx.save();
      ctx.beginPath();
      ctx.rect(x + 4, y, w - 8, headerHeight - 1);
      ctx.clip();
      const caption = basename(start) + path.slice(start.length).replaceAll('\\', ' › ');
      ctx.fillText(caption + ' · ' + bytes(size), x + 4, y + 1);
      ctx.restore();
    }
  });

  function locate(event) {
    const bounds = canvas.getBoundingClientRect();
    const x = event.clientX - bounds.left;
    const y = event.clientY - bounds.top;
    const contains = (rect) =>
      x >= rect.x && x < rect.x + rect.w && y >= rect.y && y < rect.y + rect.h;
    const group = layout.groups.find((rect) => contains({ ...rect, h: rect.headerHeight }));
    return { group, index: group ? -1 : layout.tiles.findIndex(contains) };
  }

  function clearHover() {
    hovered = -1;
    activeGroup = null;
  }

  function updateHover(event) {
    const { group, index } = locate(event);
    hovered = index;
    activeGroup = group ?? null;
  }

  function openAt(event) {
    if (busy) return;
    const { group, index } = locate(event);
    if (group) {
      void selectTile({ path: group.path, is_dir: true });
    } else {
      activate(scope.tiles[index]);
    }
  }

  function activate(tile) {
    if (!tile || busy) return;
    if (tile.row) {
      void selectTile(tile.row, tile.parent);
    } else if (tile.parent !== scope.path) {
      void selectTile({ path: tile.parent, is_dir: true });
    }
  }

  function navigate(event) {
    activeGroup = null;
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      activate(active);
    } else if (['ArrowLeft', 'ArrowUp', 'ArrowRight', 'ArrowDown'].includes(event.key)) {
      event.preventDefault();
      const direction = ['ArrowLeft', 'ArrowUp'].includes(event.key) ? -1 : 1;
      hovered = Math.max(0, Math.min(scope.tiles.length - 1, hovered + direction));
    }
  }

  const selectedIndex = $derived(
    selectedPath ? scope.tiles.findIndex((tile) => tile.row?.path === selectedPath) : -1,
  );
  const highlighted = $derived(activeGroup ? null : layout.tiles[hovered >= 0 ? hovered : selectedIndex]);
</script>

<div id="map-panel">
  <div class="map-heading">
    <span class="map-title">{t('map')}</span>
    <span class="map-detail" title={activeGroup?.path ?? active?.row?.path ?? active?.parent ?? ''}>
      {#if activeGroup}
        {activeGroup.path} · {bytes(activeGroup.size)}
      {:else if active}
        {active.row?.path ?? active.parent + ' · ' + label(active)} · {bytes(active.bytes)}
      {:else}
        {bytes(mapped)}
      {/if}
    </span>
  </div>
  <div id="disk-map" role="application" bind:clientWidth={width} bind:clientHeight={height}>
    <canvas
      bind:this={canvas}
      tabindex="0"
      aria-label={active ? label(active) + ' · ' + bytes(active.bytes) : t('map')}
      onpointermove={updateHover}
      onpointerleave={clearHover}
      onclick={openAt}
      oncontextmenu={(event) => {
        const { group, index } = locate(event);
        void contextMenu(event, group?.path ?? scope.tiles[index]?.row?.path);
      }}
      onkeydown={navigate}
    ></canvas>
    {#if highlighted}
      <span
        class="highlight"
        style:left={highlighted.x + 'px'}
        style:top={highlighted.y + 'px'}
        style:width={highlighted.w + 'px'}
        style:height={highlighted.h + 'px'}
      ></span>
    {/if}
    {#if wholeDisk}
      {const used = $derived(summary.used_bytes / summary.total_bytes)}
      {#if used > mapFraction}
        <span
          class="capacity other"
          style:left={mapFraction * 100 + '%'}
          style:width={(used - mapFraction) * 100 + '%'}
          title={t('otherUsed') + ' · ' + bytes(summary.used_bytes - mapped)}
        >{t('other')}</span>
      {/if}
      {#if used < 1}
        <span
          class="capacity free"
          style:left={used * 100 + '%'}
          style:width={(1 - used) * 100 + '%'}
          title={t('free') + ' · ' + bytes(summary.free_bytes)}
        >{t('free')}</span>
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
    display: flex;
    justify-content: space-between;
    gap: 12px;
    flex: none;
    min-width: 0;
    width: 100%;
    overflow: hidden;
    line-height: 18px;
    white-space: nowrap;
    padding: 8px 0 6px;
    color: var(--muted);
  }

  .map-title {
    flex: none;
  }

  .map-detail {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  #disk-map {
    position: relative;
    flex: 1;
    background: #242323;
    border: 1px solid var(--line);
    overflow: hidden;
  }

  canvas,
  .highlight {
    position: absolute;
    inset: 0;
  }

  canvas {
    width: 100%;
    height: 100%;
  }

  .highlight {
    pointer-events: none;
    background: #fff3;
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
