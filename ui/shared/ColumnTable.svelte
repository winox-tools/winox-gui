<script>
  import { t } from '../i18n.svelte.js';

  let { columns, hiddenFields = [], storageKey, sort, ascending, onSort, rows, after, flexible = 'name' } = $props();
  const minWidth = 64;
  let columnWidths = $state(loadWidths());
  let columnOrder = $state(loadOrder());
  let availableWidth = $state(0);
  let headerDrag;
  let suppressClick = false;
  let dropTarget = $state('');
  let resizing;

  const visibleColumns = $derived(columnOrder
    .map((field) => columns.find((column) => column.field === field))
    .filter((column) => column && !hiddenFields.includes(column.field)));
  const fittedWidths = $derived.by(() => {
    const fixed = visibleColumns.filter(({ field }) => field !== flexible);
    const preferred = fixed.map(({ field, width }) => columnWidths[field] ?? width ?? 76);
    const extra = preferred.reduce((sum, width) => sum + width - minWidth, 0);
    const allowance = Math.max(0, availableWidth - minWidth * visibleColumns.length);
    const factor = availableWidth && extra > allowance ? allowance / extra : 1;
    return Object.fromEntries(fixed.map(({ field }, index) => [
      field,
      minWidth + (preferred[index] - minWidth) * factor,
    ]));
  });

  function loadWidths() {
    try {
      const saved = JSON.parse(localStorage.getItem(storageKey));
      return Object.fromEntries(columns.flatMap(({ field }) => {
        const width = saved?.[field];
        return Number.isFinite(width) && width >= minWidth ? [[field, width]] : [];
      }));
    } catch {
      return {};
    }
  }

  function storeWidths() {
    localStorage.setItem(storageKey, JSON.stringify(columnWidths));
  }

  function resizeBounds(handle, field) {
    const headers = handle.closest('tr').cells;
    const index = visibleColumns.findIndex((column) => column.field === field);
    const next = visibleColumns[index + 1].field;
    const width = headers[index].getBoundingClientRect().width;
    const nextWidth = headers[index + 1].getBoundingClientRect().width;
    columnWidths = { ...columnWidths, ...fittedWidths };
    return { field, next, width, nextWidth };
  }

  function applyResize({ field, next, width, nextWidth }, delta) {
    const change = Math.min(nextWidth - minWidth, Math.max(minWidth - width, delta));
    if (field !== flexible) columnWidths[field] = width + change;
    if (next !== flexible) columnWidths[next] = nextWidth - change;
  }

  function startResize(event, field) {
    if (event.button !== 0 || !event.isPrimary) return;
    const handle = event.currentTarget;
    resizing = {
      ...resizeBounds(handle, field),
      pointer: event.pointerId,
      startX: event.clientX,
    };
    handle.setPointerCapture(event.pointerId);
  }

  function resize(event) {
    if (resizing?.pointer !== event.pointerId) return;
    applyResize(resizing, event.clientX - resizing.startX);
  }

  function finishResize(event) {
    if (resizing?.pointer !== event.pointerId) return;
    resizing = null;
    storeWidths();
  }

  function resizeWithKeys(event, field) {
    if (!['ArrowLeft', 'ArrowRight'].includes(event.key)) return;
    event.preventDefault();
    applyResize(resizeBounds(event.currentTarget, field), event.key === 'ArrowLeft' ? -8 : 8);
    storeWidths();
  }
  function loadOrder() {
    const fields = columns.map(({ field }) => field);
    try {
      const stored = JSON.parse(localStorage.getItem(storageKey + '-order'));
      if (Array.isArray(stored) && stored.length === fields.length
        && fields.every((field) => stored.includes(field))) return stored;
    } catch {
      return fields;
    }
    return fields;
  }

  function swap(first, second) {
    const from = columnOrder.indexOf(first);
    const to = columnOrder.indexOf(second);
    if (from === to || from < 0 || to < 0) return;
    const order = [...columnOrder];
    [order[from], order[to]] = [order[to], order[from]];
    columnOrder = order;
    localStorage.setItem(storageKey + '-order', JSON.stringify(order));
  }

  function startSwap(event, field) {
    if (event.button !== 0 || !event.isPrimary) return;
    const button = event.currentTarget;
    headerDrag = {
      field,
      pointer: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      table: button.closest('table'),
      moved: false,
    };
    suppressClick = false;
    button.setPointerCapture(event.pointerId);
  }

  function moveSwap(event) {
    if (headerDrag?.pointer !== event.pointerId) return;
    const distance = Math.hypot(event.clientX - headerDrag.startX, event.clientY - headerDrag.startY);
    if (!headerDrag.moved && distance < 5) return;
    headerDrag.moved = true;
    const target = document.elementFromPoint(event.clientX, event.clientY)?.closest('th[data-column]');
    const field = target?.closest('table') === headerDrag.table ? target.dataset.column : '';
    dropTarget = field === headerDrag.field ? '' : field;
  }

  function completeSwap(event) {
    if (headerDrag?.pointer !== event.pointerId) return;
    moveSwap(event);
    const { field, moved } = headerDrag;
    if (moved) {
      suppressClick = true;
      setTimeout(() => { suppressClick = false; }, 0);
      if (dropTarget) swap(field, dropTarget);
    }
    cancelSwap(event);
  }

  function cancelSwap(event) {
    if (headerDrag?.pointer !== event.pointerId) return;
    headerDrag = null;
    dropTarget = '';
  }
  function swapWithKeys(event, field) {
    if (!event.altKey || !['ArrowLeft', 'ArrowRight'].includes(event.key)) return;
    const index = visibleColumns.findIndex((column) => column.field === field);
    const neighbor = visibleColumns[index + (event.key === 'ArrowLeft' ? -1 : 1)];
    if (!neighbor) return;
    event.preventDefault();
    swap(field, neighbor.field);
  }
</script>

<div class="table-scroll" bind:clientWidth={availableWidth}>
  <table>
    <colgroup>
      {#each visibleColumns as { field } (field)}
        <col style:width={field === flexible ? undefined : fittedWidths[field] + 'px'} />
      {/each}
    </colgroup>
    <thead>
      <tr>
        {#each visibleColumns as { field, label }, index (field)}
          <th class={{ numeric: field !== flexible }} aria-sort={sort === field ? (ascending ? 'ascending' : 'descending') : undefined}
            data-column={field}
            data-drop={dropTarget === field ? '' : undefined}
            >
            <button
              class="quiet column-title"
              title={t('moveColumn')}
              onclick={() => { if (!suppressClick) onSort(field); }}
              onpointerdown={(event) => startSwap(event, field)}
              onpointermove={moveSwap}
              onpointerup={completeSwap}
              onlostpointercapture={cancelSwap}
              onkeydown={(event) => swapWithKeys(event, field)}
            >
              {t(label)}{sort === field ? (ascending ? ' ↑' : ' ↓') : ''}
            </button>
            {#if index < visibleColumns.length - 1}
              <button
                class="resize-handle"
                aria-label={t('resizeColumn') + ' · ' + t(label)}
                title={t('resizeColumn')}
                onpointerdown={(event) => startResize(event, field)}
                onpointermove={resize}
                onlostpointercapture={finishResize}
                onkeydown={(event) => resizeWithKeys(event, field)}
              ></button>
            {/if}
          </th>
        {/each}
      </tr>
    </thead>
    {@render rows(visibleColumns)}
  </table>
  {@render after?.()}
</div>

<style>
  table :global(td),
  th {
    width: auto;
    text-align: left;
    font-variant-numeric: tabular-nums;
  }

  .numeric button {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  th {
    position: relative;
    padding-right: 12px;
  }

  .resize-handle:not(:disabled) {
    position: absolute;
    inset: 0 0 0 auto;
    width: 9px;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: transparent;
    cursor: col-resize;
    touch-action: none;
  }

  .resize-handle::after {
    content: '';
    position: absolute;
    inset: 5px 2px 5px auto;
    width: 1px;
    background: var(--line);
  }

  .resize-handle:hover::after,
  .resize-handle:focus-visible::after {
    background: var(--accent);
  }

  th[data-drop] {
    box-shadow: inset 0 -2px var(--accent);
  }

  .column-title:not(:disabled) {
    cursor: grab;
    touch-action: none;
    user-select: none;
  }

  table {
    width: 100%;
  }
</style>
