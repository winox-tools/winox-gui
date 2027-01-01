<script>
  import { t } from '../i18n.svelte.js';
  import DiskMap from './DiskMap.svelte';
  import { basename, bytes, number, percent } from '../format.js';

  let { vm, drives, busy } = $props();
  const drive = $derived(vm.drive);
  const diskView = $derived(vm.view);
  const scope = $derived(vm.scope);
  const summary = $derived(vm.summary);
  const selectedPath = $derived(vm.selectedPath);
  const columns = [
    { field: 'name', label: 'fileName' },
    { field: 'share', label: 'share' },
    { field: 'size', label: 'size', width: 100 },
    { field: 'items', label: 'itemTotal', treeOnly: true },
    { field: 'files', label: 'files', treeOnly: true },
    { field: 'folders', label: 'folders', treeOnly: true },
  ];

  const inTree = $derived(diskView === 'overview');
  const scopeSize = $derived(scope?.rows.reduce((sum, row) => sum + row.size, 0) ?? 0);
  const visibleColumns = $derived(columns.filter(({ treeOnly }) => !treeOnly || inTree));
  const shareTotal = $derived(inTree ? scopeSize : (summary?.used_bytes ?? 0));

  function search(event) {
    event.preventDefault();
    const query = vm.query.trim();
    if (query) void vm.queryDisk('search', query);
  }

  function openDirectory(row) {
    if (row.is_dir) void vm.openFolder(row.path);
  }
</script>

<section class="workspace" aria-label={t('drives')}>
  <div class="toolbar">
    <select
      aria-label={t('volume')}
      value={drive}
      disabled={busy}
      onchange={(event) => vm.chooseDrive(event.currentTarget.value)}
    >
      {#each drives as item}<option value={item}>{item}</option>{/each}
    </select>
    <button class="primary" disabled={busy || !drive} onclick={() => vm.scan()}>
      {t('scan')}
    </button>
    <span class="spacer"></span>
    <select
      aria-label={t('view')}
      value={diskView}
      disabled={busy || !drive}
      onchange={(event) => {
        const select = event.currentTarget;
        const view = select.value;
        select.value = diskView;
        vm.queryDisk(view);
      }}
    >
      <option value="overview">{t('tree')}</option>
      <option value="files">{t('largeFiles')}</option>
      <option value="folders">{t('largeFolders')}</option>
      <option value="duplicates">{t('duplicates')}</option>
      {#if diskView === 'search'}<option value="search">{t('search')}</option>{/if}
    </select>
    <form onsubmit={search}>
      <input
        type="search"
        aria-label={t('searchVolume')}
        placeholder={t('searchVolume')}
        bind:value={vm.query}
      />
      <button disabled={busy || !drive || !vm.query.trim()}>{t('find')}</button>
    </form>
  </div>
  {#if summary}
    <div class="metrics">
      <span>{t('used')} <b>{bytes(summary.used_bytes)}</b></span>
      <span>{t('free')} <b>{bytes(summary.free_bytes)}</b></span>
      <span>{t('total')} <b>{bytes(summary.total_bytes)}</b></span>
      <span>{t('files')} <b>{number.format(summary.files)}</b></span>
      <span>{t('folders')} <b>{number.format(summary.directories)}</b></span>
    </div>
  {/if}
  <div class="pathbar">
    {#if diskView === 'overview' && scope && !vm.atRoot}
      <button
        disabled={busy}
        aria-label={t('parentFolder')}
        onclick={() => vm.openParent()}
      >
        ↑
      </button>
    {/if}
    <span title={vm.location}>{vm.location}</span>
  </div>
  <div class="table-scroll">
    <table>
      <thead>
        <tr>
          {#each visibleColumns as { field, label } (field)}
            <th aria-sort={vm.sort === field ? (vm.ascending ? 'ascending' : 'descending') : undefined}>
              <button class="quiet" onclick={() => vm.sortBy(field)}>
                {t(label)}{vm.sort === field ? (vm.ascending ? ' ↑' : ' ↓') : ''}
              </button>
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each vm.shownRows as row}
          <tr class={{ selected: selectedPath === row.path }}>
            {#each visibleColumns as { field } (field)}
              {#if field === 'name'}
                <td>
                  <button
                    class="quiet"
                    title={row.path}
                    onclick={() => (vm.selectedPath = row.path)}
                    ondblclick={() => openDirectory(row)}
                    onkeydown={(event) => {
                      if (event.key === 'Enter') openDirectory(row);
                    }}
                  >
                    {row.is_dir ? '▸ ' : ''}{vm.results ? row.path : basename(row.path)}
                  </button>
                </td>
              {:else if field === 'share'}
                <td class="numeric share" style:--share={(shareTotal ? Math.min(1, row.size / shareTotal) : 0) * 100 + '%'}>
                  {percent(row.size, shareTotal)}
                </td>
              {:else}
                <td class="numeric">
                  {field === 'size' ? bytes(row.size) : number.format(field === 'items' ? row.files + row.folders : row[field])}
                </td>
              {/if}
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
      {#if vm.remaining > 0}
        <button class="more" onclick={() => vm.showMore()}>
          {t('showMore')} {vm.remaining}
        </button>
      {:else if scope && !vm.rows.length}
        <p class="empty">{t('empty')}</p>
      {/if}
  </div>
  {#if scope && diskView === 'overview'}
    <DiskMap
      {scope}
      {summary}
      {busy}
      atRoot={vm.atRoot}
      {selectedPath}
      selectTile={(row, parent) => vm.selectTile(row, parent)}
    />
  {/if}
</section>

<style>
  .share {
    background: linear-gradient(90deg, #ff890029 var(--share), transparent var(--share));
  }

  td {
    height: 26px;
  }

  .pathbar span {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  form {
    display: flex;
    gap: 5px;
  }

  .metrics {
    display: flex;
    gap: 20px;
    padding: 8px 0 12px;
    color: var(--muted);
    flex-wrap: wrap;
  }

  .metrics b {
    color: #eae6e1;
    padding-left: 5px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .pathbar button {
    padding: 2px 9px;
  }
</style>
