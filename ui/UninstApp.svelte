<script>
  import { onMount } from 'svelte';
  import AppShell from './AppShell.svelte';
  import ApplicationsView from './views/ApplicationsView.svelte';
  import { Applications } from './viewmodels/applications.svelte.js';
  import { Dialogs } from './viewmodels/dialogs.svelte.js';
  import { Workspace } from './viewmodels/workspace.svelte.js';

  const workspace = new Workspace();
  const dialogs = new Dialogs();
  const apps = new Applications(workspace, dialogs);

  onMount(() => workspace.mount(() => void apps.load()));
</script>

<AppShell title="Winox uninst" {workspace} {dialogs} {apps}>
  <ApplicationsView vm={apps} busy={workspace.busy} />
</AppShell>
