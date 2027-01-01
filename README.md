# winox-gui

A modular Windows desktop app for Winox utilities, built with [Tauri](https://v2.tauri.app/) and [Svelte](https://svelte.dev/). Run `mftree` and `uninst` on demand from their portable releases.

## Features

- Downloads and runs portable releases on demand, then removes the temporary files
- Detects locally installed Winox modules and uses them when available
- Shows NTFS capacity, ranked files and folders, and an interactive size treemap
- Browses folders, searches by name, and groups possible duplicate files by size
- Lists installed Windows applications with search, sizes, and an app details pane
- Runs the selected app's uninstaller and reviews leftover files and registry entries
- Quarantines selected leftovers and restores earlier quarantine sessions
- Removes individual modules after confirmation

## Requirements

- Windows 10/11 with x64 support
- Administrator rights for the `mftree` disk overview, which reads the NTFS Master File Table
- Microsoft Edge WebView2 Runtime for the Tauri desktop app
- Rust stable with the MSVC toolchain, Windows SDK, and Node.js 22.12+ on the 22.x line or Node.js 24+ for development

## Run

Select an action to download the utility's pinned release ZIP from GitHub. Winox checks the archive against the published SHA-256 checksum, runs the executable in a temporary directory, and removes that directory when the command exits. Portable actions require an internet connection.

## Usage

### Disks (mftree)

Select a volume and scan it. If needed, Windows asks for administrator rights to run mftree. Use the capacity overview, size treemap, and sortable table to find large items. Click a folder in the treemap or double-click it in the table to open it. Search scans the selected volume for a literal name; the duplicate view groups candidates by size.

### Applications (uninst)

Open the applications view and select a row to inspect the publisher, version, path, and size. You can measure folder sizes, run the app's registered uninstaller, or scan for leftovers. Review each match, select the items you want to quarantine, and confirm the operation. Open the quarantine view to restore an earlier session. The orphaned-folders view shows advisory results.

## Development

```powershell
npm ci
npm run dev
```

Tauri starts Vite on `127.0.0.1:1420` and opens the Windows desktop app. Zed includes a **Winox: run Tauri** task. To use local utilities, place `mftree.exe` and `uninst.exe` beside `src-tauri\target\debug\winox-gui.exe`.

Run `npm run build` to build the portable Tauri executable at `src-tauri\target\release\winox-gui.exe`.

## License

[MIT](LICENSE)
