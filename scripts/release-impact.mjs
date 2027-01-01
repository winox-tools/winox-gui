import { execFileSync } from 'node:child_process';
import { posix as path } from 'node:path';

const [product, baseArg = '', after = 'HEAD'] = process.argv.slice(2);
const before = baseArg.replace(/^--before=/, '');
if (!['mftree', 'uninst'].includes(product)) {
  throw new Error('Expected mftree or uninst');
}

function git(args) {
  return execFileSync('git', args, { encoding: 'utf8' });
}

const app = 'src-tauri/apps/winox-' + product;

function imports(source) {
  const pattern = /\b(?:import\s*(?:\(\s*)?|\bfrom\s*)['"]([^'"]+)['"]|(?:src|href)=['"]([^'"]+)['"]/g;
  return Array.from(source.matchAll(pattern), ([, imported, linked]) => imported ?? linked);
}

function dependencies(revision) {
  const files = new Set(git(['ls-tree', '-r', '--name-only', '-z', revision]).split('\0'));
  const visited = new Set();
  const pending = [app + '/app.js', app + '/index.html'];
  while (pending.length) {
    const file = pending.pop();
    if (visited.has(file) || !files.has(file)) continue;
    visited.add(file);
    if (!/\.(?:[cm]?[jt]sx?|svelte|html)$/.test(file)) continue;
    for (const specifier of imports(git(['show', revision + ':' + file]))) {
      if (!specifier.startsWith('.') && !specifier.startsWith('@winox/ui/')) continue;
      const resolved = specifier.startsWith('@winox/ui/')
        ? 'ui/' + specifier.slice('@winox/ui/'.length)
        : path.normalize(path.join(path.dirname(file), specifier));
      const target = ['', '.js', '.ts', '.svelte', '/index.js'].map((suffix) => resolved + suffix)
        .find((candidate) => files.has(candidate));
      if (target) pending.push(target);
    }
  }
  return visited;
}

const shared = new Set([
  'Cargo.toml', 'Cargo.lock', 'package.json', 'package-lock.json', 'vite.config.js', 'ui/package.json',
  'src/lib.rs', 'src/elevated.rs', 'src/release.ps1', 'src/backend.rs',
  'src-tauri/Cargo.toml', 'src-tauri/Cargo.lock', 'src-tauri/src/lib.rs',
]);
const specific = product === 'mftree'
  ? new Set(['src/volume_tree.rs', 'src-tauri/src/disk_files.rs', 'src-tauri/src/shell_menu.rs'])
  : new Set(['src-tauri/src/app_icons.rs']);

if (!before) {
  console.log('true');
} else {
  const importsInEitherVersion = new Set([...dependencies(before), ...dependencies(after)]);
  const changed = git(['diff', '--name-only', '-z', before, after]).split('\0');
  console.log(changed.some((file) => file.startsWith(app + '/') || file.startsWith('src-tauri/icons/')
    || shared.has(file) || specific.has(file) || importsInEitherVersion.has(file)));
}
