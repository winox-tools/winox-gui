import { t } from '../i18n.svelte.js';
import { number } from '../format.js';

const pageSize = 300;

export class Disks {
  drive = $state('');
  query = $state('');
  view = $state('overview');
  volume = $state(null);
  results = $state(null);
  selectedPath = $state('');
  ascending = $state(false);
  limit = $state(pageSize);

  summary = $derived(this.volume?.summary);
  scope = $derived(this.volume?.scope);
  root = $derived(this.drive + '\\');
  atRoot = $derived(this.scope?.path === this.root);
  rows = $derived.by(() => {
    const rows = this.results ?? this.scope?.rows ?? [];
    const direction = this.ascending ? 1 : -1;
    return rows.toSorted((a, b) => direction * (a.size - b.size));
  });
  shownRows = $derived(this.rows.slice(0, this.limit));
  remaining = $derived(Math.min(pageSize, this.rows.length - this.limit));
  location = $derived(
    this.view === 'overview'
      ? (this.scope?.path ?? t('chooseVolume'))
      : this.drive + ' · ' + t('resultCount', { count: number.format(this.rows.length) }),
  );

  constructor(workspace) {
    this.workspace = workspace;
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

  openParent() {
    if (!this.scope || this.atRoot) return;
    const { path } = this.scope;
    const parent = path.slice(0, path.lastIndexOf('\\'));
    return this.openFolder(parent === this.drive ? this.root : parent);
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
        this.view = view;
        this.results = data;
        this.limit = pageSize;
      },
    );
  }

  toggleSort() {
    this.ascending = !this.ascending;
    this.limit = pageSize;
  }

  showMore() {
    this.limit += pageSize;
  }

  selectTile(row) {
    if (row.is_dir) return this.openFolder(row.path);
    this.selectedPath = row.path;
  }
}
