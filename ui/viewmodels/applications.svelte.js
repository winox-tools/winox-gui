import { parseInstallDate } from '../model/install-date.js';
import { winox } from '../model/winox.js';

export class Applications {
  entries = $state(null);
  query = $state('');
  selectedKey = $state('');
  checked = $state({});
  sort = $state(null);
  ascending = $state(false);
  icons = $state({});
  measuring = $state(false);
  sizeError = $state('');
  #iconRequest = 0;

  shown = $derived.by(() => {
    const query = this.query.trim().toLocaleLowerCase();
    const matches = (this.entries ?? []).filter(
      ({ name, publisher, version }) => {
        return [name, publisher, version].some((value) =>
          value.toLocaleLowerCase().includes(query),
        );
      },
    );
    const field = this.sort;
    if (!field) return matches;

    const direction = this.ascending ? 1 : -1;
    return matches.sort((a, b) => {
      if (field === 'name' || field === 'version') {
        return direction * a[field].localeCompare(b[field], undefined, { numeric: true });
      }
      if (a[field] == null) return b[field] == null ? 0 : 1;
      if (b[field] == null) return -1;
      return direction * (a[field] - b[field]);
    });
  });
  selected = $derived(
    this.shown.find((app) => app.registry_key === this.selectedKey) ??
      this.shown[0],
  );
  selectedIds = $derived(
    Object.keys(this.checked).filter((id) => this.checked[id]),
  );

  constructor(workspace, dialogs) {
    this.workspace = workspace;
    this.dialogs = dialogs;
  }

  load() {
    return this.workspace.run({ action: 'apps' }, (data) => {
      const previous = new Map(
        (this.entries ?? []).map((app) => [app.registry_key, app]),
      );
      this.entries = data.map((app) => {
        const old = previous.get(app.registry_key);
        const size = this.matchesInstallation(app, old) ? old : null;
        return {
          ...app,
          installTime: parseInstallDate(app.install_date),
          size_bytes: size?.size_bytes ?? null,
          size_source: size?.size_source ?? null,
          size_paths: size?.size_paths ?? [],
        };
      });
      void this.loadIcons();
      void this.measureSizes();
    });
  }

  matchesInstallation(app, measured) {
    return (
      measured &&
      measured.version === app.version &&
      measured.install_location === app.install_location
    );
  }

  async measureSizes(refresh = false) {
    if (this.measuring || !this.entries?.length) return;
    this.measuring = true;
    this.sizeError = '';
    try {
      const sizes = await winox.applicationSizes(refresh);
      const byKey = new Map(sizes.map((size) => [size.registry_key, size]));
      for (const app of this.entries) {
        const size = byKey.get(app.registry_key);
        if (this.matchesInstallation(app, size)) {
          app.size_bytes = size.size_bytes;
          app.size_source = size.size_source;
          app.size_paths = size.size_paths;
        }
      }
    } catch (error) {
      this.sizeError = String(error);
    } finally {
      this.measuring = false;
    }
  }

  async loadIcons() {
    const request = ++this.#iconRequest;
    try {
      const icons = await winox.applicationIcons();
      if (request === this.#iconRequest) this.icons = icons;
    } catch (error) {
      console.warn('Could not load application icons', error);
    }
  }

  sortBy(field) {
    if (this.selected) this.selectedKey = this.selected.registry_key;
    this.ascending = this.sort === field ? !this.ascending : field === 'name' || field === 'version';
    this.sort = field;
  }

  moveSelection(offset) {
    if (!this.selected) return;
    const index = this.shown.indexOf(this.selected);
    const next = Math.max(0, Math.min(this.shown.length - 1, index + offset));
    this.selectedKey = this.shown[next].registry_key;
  }

  forceRemovalPlan(app) {
    return this.workspace.run(
      { action: 'force_removal_plan', key: app.registry_key },
      (scan) => {
        this.checked = Object.fromEntries(
          scan.items
            .filter((item) => item.removable && !item.blocked)
            .map((item) => [item.id, true]),
        );
        this.dialogs.show({
          kind: 'force-removal',
          title: 'forceRemoval',
          subject: scan.target,
          scan,
        });
      },
    );
  }

  showReport(items) {
    this.dialogs.show({ kind: 'report', title: 'report', items });
  }

  async uninstall(app) {
    const accepted = await this.dialogs.ask(
      'uninstallAndScan',
      'uninstallPrompt',
      'startUninstall',
      { name: app.name },
    );
    if (!accepted) return;

    const complete = await this.workspace.run(
      { action: 'uninstall', key: app.registry_key },
      (report) => this.showUninstallReport(report),
    );
    if (complete) await this.load();
  }

  showUninstallReport(report) {
    this.checked = {};
    this.dialogs.show({
      kind: 'uninstalled',
      title: 'uninstall',
      subject: report.app,
      report,
      scan: report.session_id
        ? { session: report.session_id, items: report.leftovers }
        : null,
    });
  }

  quarantine() {
    return this.workspace.run({ action: 'quarantine' }, (items) => {
      this.dialogs.show({ kind: 'quarantine', title: 'quarantine', items });
    });
  }

  orphans() {
    return this.workspace.run({ action: 'orphans' }, (items) => {
      this.dialogs.show({
        kind: 'orphans',
        title: 'orphans',
        items,
      });
    });
  }

  async restore(session) {
    const accepted = await this.dialogs.ask(
      'restoreItems',
      'restorePrompt',
      'restore',
      { session },
    );
    if (accepted) {
      await this.workspace.run({ action: 'restore', session }, (items) =>
        this.showReport(items),
      );
    } else {
      await this.quarantine();
    }
  }

  async clean(scan, permanent = false) {
    const ids = this.selectedIds;
    const previous = this.dialogs.current;
    const accepted = await this.dialogs.ask(
      permanent ? 'deleteWithoutRestore' : 'toQuarantine',
      permanent ? 'permanentRemovalPrompt' : 'selectedCount',
      permanent ? 'deleteWithoutRestore' : 'move',
      { count: ids.length },
    );
    if (accepted) {
      const complete = await this.workspace.run(
        { action: 'clean', session: scan.session, ids, permanent },
        (items) => this.showReport(items),
      );
      if (complete) await this.load();
    } else {
      this.dialogs.show(previous);
    }
  }
}
