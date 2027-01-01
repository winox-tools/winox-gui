<script>
  import { bytes } from '../format.js';
  import { formatInstallDate } from '../model/install-date.js';

  let { vm, busy } = $props();
  const app = $derived(vm.selected);
</script>

<aside aria-label="Сведения о приложении">
  {#if app}
    <h2>{app.name}</h2>
    <dl>
      <dt>Издатель</dt>
      <dd>{app.publisher || '—'}</dd>
      <dt>Версия</dt>
      <dd>{app.version || '—'}</dd>
      <dt>Установлено</dt>
      <dd>{formatInstallDate(app.installTime)}</dd>
      <dt>Папка установки</dt>
      <dd>{app.install_location || '—'}</dd>
      {#if app.size_bytes != null}
        <dt>
          {app.size_source === 'install_and_data'
            ? 'Размер с учётом связанных данных'
            : app.size_source === 'folder'
              ? 'Размер папки установки'
              : 'Размер по данным реестра'}
        </dt>
        <dd>{bytes(app.size_bytes)}</dd>
      {/if}
      <dt>Область установки</dt>
      <dd>{app.scope || '—'}</dd>
    </dl>
    <details class="size-details">
      <summary>Что входит в размер</summary>
      {#if app.size_paths?.length}
        <ul>
          {#each app.size_paths as entry (entry.path)}
            <li>
              <span>{entry.path}</span>
              <small>
                {entry.role === 'install' ? 'Установка' : 'Связанные файлы'} · {bytes(
                  entry.size_bytes,
                )}
              </small>
            </li>
          {/each}
        </ul>
      {:else if vm.measuring}
        <p>Измеряем папки и связанные файлы…</p>
      {:else if app.size_source === 'registry_estimated'}
        <p>Windows сообщает общую оценку без списка путей.</p>
      {:else}
        <p>Учтённые пути отсутствуют.</p>
      {/if}
    </details>
    <div class="actions">
      <button
        class="primary"
        disabled={busy || !app.can_uninstall}
        onclick={() => vm.uninstall(app)}
      >
        Деинсталляция
      </button>
      <button
        class="danger"
        disabled={busy}
        onclick={() => vm.forceRemovalPlan(app)}
      >
        Принудительное удаление
      </button>
    </div>
  {:else}
    <span class="empty">Выберите приложение</span>
  {/if}
</aside>

<style>
  aside {
    min-height: 0;
    border: 1px solid var(--line);
    overflow: auto;
    padding: 14px;
    background: var(--panel);
    overflow-wrap: anywhere;
  }
  h2 {
    font-size: 16px;
    margin: 0 0 14px;
    font-weight: 600;
  }

  dl {
    margin: 0 0 16px;
  }

  dt {
    color: var(--muted);
    margin-top: 9px;
  }

  dd {
    margin: 2px 0 0;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }

  .size-details {
    margin-bottom: 16px;
  }

  .size-details summary {
    cursor: pointer;
  }

  .size-details ul {
    padding-left: 18px;
  }

  .size-details li {
    margin: 6px 0;
  }

  .size-details small {
    display: block;
    color: var(--muted);
  }
</style>
