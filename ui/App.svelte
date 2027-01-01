<script>
  import { onMount } from 'svelte';
  import Navigation from './views/Navigation.svelte';
  import DiskView from './views/DiskView.svelte';
  import ApplicationsView from './views/ApplicationsView.svelte';
  import WorkspaceDialog from './views/WorkspaceDialog.svelte';
  import { Workspace } from './viewmodels/workspace.svelte.js';
  import { Disks } from './viewmodels/disks.svelte.js';
  import { Applications } from './viewmodels/applications.svelte.js';
  import { Dialogs } from './viewmodels/dialogs.svelte.js';

  const workspace = new Workspace();
  const dialogs = new Dialogs();
  const disks = new Disks(workspace);
  const apps = new Applications(workspace, dialogs);

  onMount(() =>
    workspace.mount(({ drives, systemDrive }) => {
      disks.chooseDrive(
        drives.includes(systemDrive) ? systemDrive : (drives[0] ?? ''),
      );
      if (workspace.page === 'apps') void apps.load();
    }),
  );

  function navigate(page) {
    workspace.page = page;
    if (page === 'apps' && apps.entries === null) void apps.load();
  }
</script>

<Navigation
  page={workspace.page}
  onNavigate={navigate}
  onModules={() => dialogs.show({ kind: 'modules', title: 'Модули' })}
/>

<main>
  <div class="page" hidden={workspace.page !== 'disk'}>
    <DiskView
      vm={disks}
      drives={workspace.configuration.drives}
      busy={workspace.busy}
    />
  </div>
  <div class="page" hidden={workspace.page !== 'apps'}>
    <ApplicationsView vm={apps} busy={workspace.busy} />
  </div>
</main>

<footer
  class={{ error: workspace.failed }}
  role="status"
  title={workspace.status}
>
  {workspace.status}
</footer>

<WorkspaceDialog {workspace} {apps} {dialogs} />

<style>
  main,
  .page {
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
