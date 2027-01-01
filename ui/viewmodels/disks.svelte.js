import { t } from '../i18n.svelte.js';
import { basename, number } from '../format.js';
import { winox } from '../model/winox.js';

const pageSize = 300;

export class Disks {
  drive = $state('');
  query = $state('');
  view = $state('overview');
  volume = $state.raw(null);
  results = $state(null);
  selectedPath = $state('');
  sort = $state('size');
  ascending = $state(false);
  limit = $state(pageSize);

  summary = $derived(this.volume?.summary);
  scope = $derived(this.volume?.scope);
  root = $derived(this.drive.replace(/[\\/]+$/, '') + '\\');
  atRoot = $derived(this.isRootPath(this.scope?.path));
  rows = $derived.by(() => {
    const rows = this.results ?? this.scope?.rows ?? [];
    const direction = this.ascending ? 1 : -1;
    const field = this.sort;
    if (field === 'name') {
      return rows.toSorted((a, b) => direction * basename(a.path).localeCompare(basename(b.path), undefined, { numeric: true }));
    }
    const value = (row) => {
      if (field === 'items') return row.files + row.folders;
      return row[field === 'share' ? 'size' : field];
    };
    return rows.toSorted((a, b) => {
      const first = value(a);
      const second = value(b);
      if (!Number.isFinite(first)) return Number.isFinite(second) ? 1 : 0;
      if (!Number.isFinite(second)) return -1;
      return direction * (first - second);
    });
  });
  shownRows = $derived(this.rows.slice(0, this.limit));
  remaining = $derived(Math.min(pageSize, this.rows.length - this.limit));
  location = $derived(
    this.view === 'overview'
      ? (this.scope?.path ?? t('chooseVolume'))
      : this.drive + ' · ' + t('resultCount', { count: number.format(this.rows.length) }),
  );

  #menuOpen = false;

  constructor(workspace, dialogs) {
    this.workspace = workspace;
    this.dialogs = dialogs;
  }

  chooseDrive(drive) {
    this.drive = drive;
    this.setVolume(null);
  }

  setVolume(volume) {
    this.volume = volume;
    this.view = 'overview';
    this.results = null;
    this.limit = pageSize;
    this.selectedPath = '';
  }

  scan() {
    if (!this.drive) return;
    return this.workspace.run(
      { action: 'volume', drive: this.drive },
      (data) => {
        this.setVolume(data);
      },
    );
  }

  openFolder(path) {
    if (!this.volume) return;
    return this.workspace.run({ action: 'folder', path }, (data) => {
      this.setVolume(data);
    });
  }

  isRootPath(path) {
    return path?.replace(/[\\/]+$/, '').toLowerCase() === this.root.slice(0, -1).toLowerCase();
  }

  openParent() {
    if (!this.scope || this.atRoot) return;
    const { path } = this.scope;
    const parent = path.slice(0, path.lastIndexOf('\\'));
    return this.openFolder(this.isRootPath(parent) ? this.root : parent);
  }

  queryDisk(view, value = '') {
    if (view === 'overview') {
      this.setVolume(this.volume);
      return;
    }
    if (!this.drive) return;

    return this.workspace.run(
      { action: 'disk_rows', drive: this.drive, view, value },
      (data) => {
        if (['items', 'files', 'folders'].includes(this.sort)) {
          this.sort = 'size';
          this.ascending = false;
        }
        this.view = view;
        this.results = data;
        this.limit = pageSize;
      },
    );
  }

  sortBy(field) {
    this.ascending = this.sort === field ? !this.ascending : field === 'name';
    this.sort = field;
    this.limit = pageSize;
  }

  showMore() {
    this.limit += pageSize;
  }

  async contextMenu(event, path) {
    event.preventDefault();
    if (!path || this.workspace.busy || this.#menuOpen) return;

    this.#menuOpen = true;
    this.selectedPath = path;
    try {
      const operation = await winox.fileMenu(path);
      if (!operation) return;
      let name;
      if (operation === 'rename') {
        name = await this.dialogs.askText('rename', basename(path));
        if (!name || name === basename(path)) return;
      } else if (operation === 'recycle') {
        const accepted = await this.dialogs.ask('recycle', 'recyclePrompt', 'recycle', { name: basename(path) });
        if (!accepted) return;
      }

      let changed = false;
      const folder = this.scope?.path;
      await this.workspace.run({ action: 'disk_file', operation, path, name }, (result) => {
        changed = result;
      });
      if (changed) {
        const updatedPath = name ? path.slice(0, path.lastIndexOf('\\') + 1) + name : '';
        if (this.results) {
          this.results = this.results.flatMap((row) => {
            if (row.path !== path && !row.path.startsWith(path + '\\')) return [row];
            return updatedPath ? [{ ...row, path: updatedPath + row.path.slice(path.length) }] : [];
          });
        }
        if (folder) {
          const insideTarget = folder === path || folder.startsWith(path + '\\');
          let refreshFolder = folder;
          if (insideTarget) {
            refreshFolder = updatedPath
              ? updatedPath + folder.slice(path.length)
              : path.slice(0, path.lastIndexOf('\\'));
          }
          await this.workspace.run({ action: 'folder', path: refreshFolder }, (data) => {
            this.volume = data;
          });
        }
        this.selectedPath = updatedPath;
      }
    } catch (error) {
      this.workspace.showError(error);
    } finally {
      this.#menuOpen = false;
    }
  }

  async selectTile(row, parent) {
    if (row.is_dir) return this.openFolder(row.path);
    if (parent && parent !== this.scope?.path && !(await this.openFolder(parent))) return;

    this.selectedPath = row.path;
  }
}
