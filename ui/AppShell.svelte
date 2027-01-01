<script>
  import { getLanguage, setLanguage, t } from './i18n.svelte.js';
  import WorkspaceDialog from './views/WorkspaceDialog.svelte';

  let { workspace, dialogs, apps = null, children } = $props();
</script>

<main>{@render children()}</main>

<footer>
  <span class={{ error: workspace.failed }} role="status" title={workspace.status}>
    {workspace.status}
  </span>
  <select
    aria-label={t('language')}
    value={getLanguage()}
    onchange={(event) => setLanguage(event.currentTarget.value)}
  >
    <option value="ru" lang="ru">Русский</option>
    <option value="en" lang="en">English</option>
  </select>
</footer>

<WorkspaceDialog {workspace} {apps} {dialogs} />

<style>
  main {
    min-width: 0;
    min-height: 0;
  }

  footer {
    border-top: 1px solid var(--line);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 0 16px;
  }

  footer span {
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  footer select {
    padding: 1px 5px;
    font-size: 12px;
  }

  footer .error {
    color: var(--danger);
  }
</style>
