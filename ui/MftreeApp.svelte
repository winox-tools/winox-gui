<script>
  import { onMount } from 'svelte';
  import AppShell from './AppShell.svelte';
  import DiskView from './views/DiskView.svelte';
  import { Dialogs } from './viewmodels/dialogs.svelte.js';
  import { Disks } from './viewmodels/disks.svelte.js';
  import { Workspace } from './viewmodels/workspace.svelte.js';

  const workspace = new Workspace();
  const dialogs = new Dialogs();
  const disks = new Disks(workspace);

  onMount(() =>
    workspace.mount(({ drives, systemDrive }) => {
      disks.chooseDrive(
        drives.includes(systemDrive) ? systemDrive : (drives[0] ?? ''),
      );
    }),
  );
</script>

<AppShell title="Winox mftree" {workspace} {dialogs}>
  <DiskView vm={disks} drives={workspace.configuration.drives} busy={workspace.busy} />
</AppShell>
