<script>
  import { t } from '../i18n.svelte.js';
  import DiskMap from './DiskMap.svelte';
  import { basename, bytes, number } from '../format.js';

  let { vm, drives, busy } = $props();
  const drive = $derived(vm.drive);
  const diskView = $derived(vm.view);
  const scope = $derived(vm.scope);
  const summary = $derived(vm.summary);
  const selectedPath = $derived(vm.selectedPath);
  const ascending = $derived(vm.ascending);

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
    <span>{vm.location}</span>
  </div>
  <div class="table-scroll">
    <table>
      <thead>
        <tr>
          <th>{t('fileName')}</th><th aria-sort={ascending ? 'ascending' : 'descending'}>
            <button class="quiet" onclick={() => vm.toggleSort()}>
              {t('size')} {ascending ? '↑' : '↓'}
            </button>
          </th>
        </tr>
      </thead>
      <tbody>
        {#each vm.shownRows as row}
          <tr class={{ selected: selectedPath === row.path }}>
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
                {row.is_dir ? '▸ ' : ''}{vm.results
                  ? row.path
                  : basename(row.path)}
              </button>
            </td>
            <td>{bytes(row.size)}</td>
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
      selectTile={(row) => vm.selectTile(row)}
    />
  {/if}
</section>

<style>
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
