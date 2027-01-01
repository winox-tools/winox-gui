# winox-gui

A shared UI library and desktop runtime for Winox utilities, built with [Tauri](https://v2.tauri.app/) and [Svelte](https://svelte.dev/).

| Application | Utility |
|---|---|
| [Winox Tree](https://github.com/winox-tools/mftree/releases/latest) | NTFS disk analysis |
| [Winox Cleaner](https://github.com/winox-tools/uninst/releases/latest) | Installed applications and leftover cleanup |

## Features

- Downloads and runs portable releases on demand, then removes the temporary files
- Runs offline when the matching CLI executable is beside the desktop app
- Shows NTFS capacity, ranked files and folders, and an interactive size treemap
- Browses folders, searches by name, and groups possible duplicate files by size
- Lists installed Windows applications with search, sizes, and an app details pane
- Runs the selected app's uninstaller and reviews leftover files and registry entries
- Quarantines selected leftovers and restores earlier quarantine sessions

## Requirements

- Windows 10/11 with x64 support
- Administrator rights for the `mftree` disk overview, which reads the NTFS Master File Table
- Microsoft Edge WebView2 Runtime for the Tauri desktop app
- Rust stable with the MSVC toolchain, Windows SDK, and Node.js 22.12+ on the 22.x line or Node.js 24+ for development

## Run

| Application | Windows x64 executable | Offline ZIP |
|---|---|---|
| Winox Tree | [winox-tree.exe](https://github.com/winox-tools/mftree/releases/latest/download/winox-tree.exe) | [winox-tree-windows-x64.zip](https://github.com/winox-tools/mftree/releases/latest/download/winox-tree-windows-x64.zip) |
| Winox Cleaner | [winox-cleaner.exe](https://github.com/winox-tools/uninst/releases/latest/download/winox-cleaner.exe) | [winox-cleaner-windows-x64.zip](https://github.com/winox-tools/uninst/releases/latest/download/winox-cleaner-windows-x64.zip) |

Launch the downloaded executable directly. The desktop app uses the matching CLI beside it when available. Otherwise, it downloads the pinned CLI ZIP, verifies its SHA-256 checksum, and runs it from a temporary directory. Extract the offline ZIP and keep the two executables together to run without network access.

New desktop downloads are published in each utility's repository. This repository contains the shared source and build scripts.

## Usage

### Disks (mftree)

Select a volume and scan it. If needed, Windows asks for administrator rights to run mftree. Use the capacity overview, size treemap, and sortable table to find large items. Click a folder in the treemap or double-click it in the table to open it. Search scans the selected volume for a literal name; the duplicate view groups candidates by size.

### Applications (uninst)

Open the applications view and select a row to inspect the publisher, version, path, and size. You can measure folder sizes, run the app's registered uninstaller, or scan for leftovers. Review each match, select the items you want to quarantine, and confirm the operation. Open the quarantine view to restore an earlier session. The orphaned-folders view shows advisory results.

## Development

```powershell
npm ci
npm run dev:uninst
npm run dev:mftree
```

Start the development commands in separate terminals to open both apps. The Vite ports are `1420` for uninst and `1421` for mftree. Zed includes a run task for each app.

Use `npm run build:uninst` and `npm run build:mftree` to build the respective executables in `src-tauri\target\release`. For offline use, place the matching utility beside the app: `uninst.exe` next to `winox-uninst.exe`, or `mftree.exe` next to `winox-mftree.exe`. Development builds use `src-tauri\target\debug`.

The packages in `src-tauri/apps` use the Svelte screens and shared components exported by `@winox/ui` in `ui/`. Each app uses the `winox-tauri` runtime with its own window, instance identity, and utility commands. The root Cargo manifest builds the Rust library by default.

## License

[MIT](LICENSE)
