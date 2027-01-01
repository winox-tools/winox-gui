<script>
  import { tick } from 'svelte';
  import ApplicationDetails from './ApplicationDetails.svelte';
  import { bytes, number } from '../format.js';
  import { formatInstallDate, isRecentInstall } from '../model/install-date.js';

  let { vm, busy } = $props();
  let appTable;

  async function handleKeys(event) {
    const offset = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!offset) return;

    event.preventDefault();
    vm.moveSelection(offset);
    await tick();
    appTable.querySelector('tr.selected button')?.focus();
  }
</script>

<section id="apps" class="workspace" aria-labelledby="apps-title">
  <div class="toolbar">
    <h1 id="apps-title">Приложения</h1>
    <input
      class="app-search"
      type="search"
      aria-label="Поиск приложений"
      placeholder="Поиск приложений"
      bind:value={vm.query}
    />
    <span class="spacer"></span>
    <button disabled={busy} onclick={() => vm.load()}>Обновить</button>
    <button
      disabled={busy || vm.measuring || !vm.entries?.length}
      onclick={() => vm.measureSizes(true)}
    >
      Пересчитать размеры
    </button>
    <button disabled={busy} onclick={() => vm.orphans()}>
      Папки без приложений
    </button>
    <button disabled={busy} onclick={() => vm.quarantine()}>Карантин</button>
  </div>
  <div class="app-layout">
    <div class="table-scroll">
      <table bind:this={appTable}>
        <thead>
          <tr>
            <th>Название</th>
            <th>Версия</th>
            <th class="size" aria-sort={vm.sortDirection('size_bytes')}>
              <button class="quiet" onclick={() => vm.sortBy('size_bytes')}>
                Размер {vm.sort === 'size_bytes'
                  ? vm.ascending
                    ? '↑'
                    : '↓'
                  : ''}
              </button>
            </th>
            <th class="installed" aria-sort={vm.sortDirection('installTime')}>
              <button class="quiet" onclick={() => vm.sortBy('installTime')}>
                Установлено {vm.sort === 'installTime'
                  ? vm.ascending
                    ? '↑'
                    : '↓'
                  : ''}
              </button>
            </th>
          </tr>
        </thead>
        <tbody>
          {#each vm.shown as app}
            <tr class={{ selected: app === vm.selected }}>
              <td>
                <button
                  class="quiet app-name"
                  title={app.name +
                    (app.publisher ? ' · ' + app.publisher : '')}
                  onclick={() => (vm.selectedKey = app.registry_key)}
                  onkeydown={handleKeys}
                >
                  {#if vm.icons[app.registry_key]}
                    <img
                      src={vm.icons[app.registry_key]}
                      alt=""
                      width="16"
                      height="16"
                    />
                  {:else}
                    <span class="icon-placeholder" aria-hidden="true"></span>
                  {/if}
                  <span class="name-label">{app.name}</span>
                </button>
              </td>
              <td title={app.version}>{app.version || '—'}</td>
              <td
                class="size"
                title={app.size_source === 'registry_estimated'
                  ? 'Оценка из реестра Windows'
                  : app.size_source === 'install_and_data'
                    ? 'Размер папки установки и связанных данных'
                    : app.size_bytes != null
                      ? 'Размер папки установки'
                      : undefined}
              >
                {app.size_source === 'registry_estimated' ? '≈ ' : ''}{bytes(
                  app.size_bytes,
                )}
              </td>
              <td class="installed">
                {formatInstallDate(app.installTime)}
                {#if isRecentInstall(app.installTime)}
                  <span class="recent" title="Установлено за последние 7 дней">
                    Новое
                  </span>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if vm.entries && !vm.shown.length}<p class="empty">
          Приложения не найдены
        </p>{/if}
    </div>
    <ApplicationDetails {vm} {busy} />
  </div>
  <div class="pathbar">
    {number.format(vm.shown.length)} из {number.format(vm.entries?.length ?? 0)}
    {#if vm.measuring}
      <span role="status">Измеряем папки приложений…</span>
    {:else if vm.sizeError}
      <span role="status" title={vm.sizeError}>
        Не удалось измерить размеры
      </span>
    {/if}
  </div>
</section>

<style>
  .app-search {
    width: clamp(200px, 25vw, 320px);
  }

  #apps th:nth-child(2) {
    width: 92px;
  }

  #apps .size {
    width: 92px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  #apps .installed {
    width: 128px;
    text-align: left;
  }

  .recent {
    margin-left: 3px;
    color: var(--accent);
    font-size: 11px;
  }

  .app-name {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .app-name img,
  .icon-placeholder {
    flex: 0 0 16px;
    height: 16px;
  }

  .icon-placeholder {
    border: 1px solid var(--line);
    border-radius: 3px;
    background: var(--panel);
  }

  .name-label {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .app-layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(235px, 30%);
    flex: 1;
    min-height: 0;
    gap: 12px;
  }
</style>
