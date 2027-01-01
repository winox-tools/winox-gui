<script>
  import WorkspaceDialog from './views/WorkspaceDialog.svelte';

  let { title, workspace, dialogs, apps = null, children } = $props();
</script>

<header class="product-header">
  <strong>{title}</strong>
  <button class="quiet" onclick={() => dialogs.show({ kind: 'modules', title: 'Модуль' })}>
    Модуль
  </button>
</header>

<main>{@render children()}</main>

<footer
  class={{ error: workspace.failed }}
  role="status"
  title={workspace.status}
>
  {workspace.status}
</footer>

<WorkspaceDialog {workspace} {apps} {dialogs} />

<style>
  main {
    min-height: 0;
    height: 100%;
  }

  footer {
    border-top: 1px solid var(--line);
    padding: 5px 16px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  footer.error {
    color: var(--danger);
  }
</style>
