<script>
  import { t } from '../i18n.svelte.js';
  import { bytes } from '../format.js';

  let { workspace, apps, dialogs } = $props();
  let dialog = $state();
  const modal = $derived(dialogs.current);
  const busy = $derived(workspace.busy);

  $effect(() => {
    if (!dialog) return;
    if (modal && !dialog.open) dialog.showModal();
    if (!modal && dialog.open) dialog.close();
  });

  function cancel(event) {
    event.preventDefault();
    dialogs.close();
  }
</script>

<dialog aria-labelledby="dialog-title" bind:this={dialog} oncancel={cancel}>
  {#if modal}
    <article>
      <header>
        <h2 id="dialog-title">{t(modal.title)}{modal.subject ? ' · ' + modal.subject : ''}</h2>
        <button aria-label={t('close')} onclick={() => dialogs.close()}>×</button>
      </header>
      <div id="dialog-content">
        {#if modal.kind === 'confirm'}
          <p>{t(modal.text, modal.values)}</p>
                {:else if modal.kind === 'text'}
          <form id="file-name-form" onsubmit={(event) => {
            event.preventDefault();
            if (modal.value.trim()) dialogs.close(modal.value);
          }}>
            <label>
              {t('newFileName')}
              <input type="text" bind:value={modal.value} required />
            </label>
          </form>
        {:else if modal.kind === 'uninstalled'}
          {const report = $derived(modal.report)}
          <p>
            {report.timed_out
              ? t('timedOut')
              : report.still_installed
                ? t('stillInstalled')
                : t('uninstallerFinished')}
          </p>
          {#if report.exit_code != null}<p>
              {t('exitCode')} {report.exit_code}
            </p>{/if}
          {#if report.warning}<p>{report.warning}</p>{/if}
        {:else if modal.kind === 'force-removal'}
          <p>
            {t('forceHelp')}
          </p>
        {:else}
          {#each modal.items as item}
            <div class="result">
              {#if modal.kind === 'quarantine'}
                <span>{item.target_name}<small>{item.created}</small></span>
                <button disabled={busy} onclick={() => apps.restore(item.id)}>
                  {t('restore')}
                </button>
              {:else if modal.kind === 'orphans'}
                <span>{item.path}</span>{bytes(item.size_bytes)}
              {:else}
                <span>
                  {item.path}<small>{item.detail}</small>
                </span>{item.status}
              {/if}
            </div>
          {:else}<p>{t('empty')}</p>{/each}
        {/if}
        {#if modal.scan}
          {#each modal.scan.items as item}
            <label class="result">
              <input
                type="checkbox"
                disabled={!item.removable || item.blocked}
                bind:checked={apps.checked[item.id]}
              />
              <span>
                {item.path}<small>
                  {item.kind} · {item.confidence} · {item.blocked_reason ||
                    item.reason}
                </small>
              </span>
            </label>
          {:else}
            <p>{t('noLeftovers')}</p>
          {/each}
        {/if}
      </div>
      <footer>
        {#if modal.kind === 'confirm'}
          <button onclick={() => dialogs.close()}>{t('cancel')}</button>
          <button class="primary" onclick={() => dialogs.close(true)}>
            {t(modal.label)}
          </button>
                {:else if modal.kind === 'text'}
          <button onclick={() => dialogs.close()}>{t('cancel')}</button>
          <button class="primary" type="submit" form="file-name-form" disabled={!modal.value.trim()}>
            {t('rename')}
          </button>
        {:else if modal.scan?.items.length}
          {const scan = $derived(modal.scan)}
          <button
            class="primary"
            disabled={busy || !apps.selectedIds.length}
            onclick={() => apps.clean(scan)}
          >
            {t('toQuarantine')} ({apps.selectedIds.length})
          </button>
          {#if modal.kind === 'force-removal'}
            <button
              class="danger"
              disabled={busy || !apps.selectedIds.length}
              onclick={() => apps.clean(scan, true)}
            >
              {t('deleteWithoutRestore')}
            </button>
          {/if}
        {/if}
      </footer>
    </article>
  {/if}
</dialog>

<style>
  dialog {
    width: min(680px, calc(100vw - 48px));
    max-height: 80vh;
    color: inherit;
    background: var(--panel);
    border: 1px solid #61584f;
    padding: 0;
    border-radius: 4px;
  }

  dialog::backdrop {
    background: #000a;
  }

  dialog article {
    display: flex;
    flex-direction: column;
    max-height: 78vh;
  }

  dialog header,
  dialog footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 14px;
    gap: 8px;
  }

  dialog header {
    border-bottom: 1px solid var(--line);
  }

  dialog footer:not(:empty) {
    border-top: 1px solid var(--line);
    justify-content: end;
  }

  dialog footer:empty {
    display: none;
  }

  dialog h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  #dialog-content {
    padding: 10px 14px;
    overflow: auto;
    overflow-wrap: anywhere;
  }

  .result {
    padding: 7px 0;
    border-bottom: 1px solid var(--line);
    display: flex;
    align-items: baseline;
    gap: 8px;
  }

  .result > span {
    flex: 1;
    min-width: 0;
  }

  .result small {
    display: block;
    color: var(--muted);
    margin-top: 3px;
  }
</style>
