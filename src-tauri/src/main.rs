#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

extern crate winox_core as winox_gui;

mod app_icons;
#[path = "../../src/backend.rs"]
mod backend;
#[path = "../../src/volume_tree.rs"]
mod volume_tree;

use app_icons::{IconSources, extract_icons};
use backend::{DiskSummary, DiskView, Request, Response};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, State};
use volume_tree::{Tile, VolumeTree};
use winox_gui::{
    Module, discover_modules, modules_directory, portable_modules, portable_modules_beside,
};

#[derive(Default)]
struct Workspace {
    volume: Option<(DiskSummary, VolumeTree)>,
}

type Shared = Arc<Mutex<Workspace>>;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum Action {
    Volume {
        drive: String,
    },
    DiskRows {
        drive: String,
        view: RowsView,
        value: String,
    },
    Folder {
        path: String,
    },
    Apps,
    ForceRemovalPlan {
        key: String,
    },
    Uninstall {
        key: String,
    },
    Clean {
        session: String,
        ids: Vec<String>,
    },
    Restore {
        session: String,
    },
    Orphans,
    Quarantine,
    RemoveModule {
        id: String,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum RowsView {
    Files,
    Folders,
    Search,
    Duplicates,
}

fn installed() -> Result<Vec<Module>, String> {
    modules_directory()
        .and_then(|path| discover_modules(&path))
        .map_err(|error| error.to_string())
}

fn modules() -> Result<Vec<Module>, String> {
    let mut list = installed()?;
    let portable = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(portable_modules_beside))
        .unwrap_or_else(portable_modules);
    for module in portable {
        if !list.iter().any(|entry| entry.id() == module.id()) {
            list.push(module);
        }
    }
    Ok(list)
}

fn drives() -> Vec<String> {
    let mask = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
    (0..26)
        .filter(|index| mask & (1 << index) != 0)
        .map(|index| format!("{}:", char::from(b'A' + index)))
        .collect()
}

#[tauri::command]
fn initialize() -> Result<Value, String> {
    let modules: Vec<_> = modules()?.iter().map(|module| {
        json!({"id": module.id(), "installed": module.is_installed(), "description": module.description()})
    }).collect();
    Ok(json!({
        "drives": drives(),
        "systemDrive": std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()),
        "modules": modules,
    }))
}

fn disk_request(drive: String, view: DiskView, value: String) -> Result<Request, String> {
    if !drives().contains(&drive) {
        return Err("Выберите доступный том Windows.".into());
    }
    Ok(Request::Disk { drive, view, value })
}

fn token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

fn scope(tree: &VolumeTree, index: usize, rows: Vec<backend::DiskRow>, tiles: Vec<Tile>) -> Value {
    let entries: Vec<_> = tiles
        .into_iter()
        .map(|tile| {
            json!({
                "x": tile.rect.x, "y": tile.rect.y,
                "width": tile.rect.width, "height": tile.rect.height,
                "bytes": tile.bytes, "count": tile.count,
                "row": tile.entry.map(|entry| tree.row(entry)),
            })
        })
        .collect();
    json!({"path": tree.row(index).path, "rows": rows, "tiles": entries})
}

#[tauri::command]
async fn execute(
    action: Action,
    app: tauri::AppHandle,
    state: State<'_, Shared>,
) -> Result<Value, String> {
    let shared = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || perform(action, &app, &shared))
        .await
        .map_err(|error| error.to_string())?
}

fn perform(action: Action, app: &tauri::AppHandle, shared: &Shared) -> Result<Value, String> {
    let mut workspace = shared
        .try_lock()
        .map_err(|_| "Дождитесь завершения текущей операции.")?;
    let (id, request) = match action {
        Action::Volume { drive } => (
            "mftree",
            disk_request(drive, DiskView::Overview, String::new())?,
        ),
        Action::DiskRows { drive, view, value } => (
            "mftree",
            disk_request(
                drive,
                match view {
                    RowsView::Files => DiskView::Files,
                    RowsView::Folders => DiskView::Folders,
                    RowsView::Search => DiskView::Search,
                    RowsView::Duplicates => DiskView::Duplicates,
                },
                value,
            )?,
        ),
        Action::Folder { path } => {
            let (summary, tree) = workspace
                .volume
                .as_ref()
                .ok_or("Сначала просканируйте том.")?;
            let index = tree
                .find(&path)
                .filter(|&index| tree.row(index).is_dir)
                .ok_or("Папка отсутствует в дереве тома.")?;
            return Ok(
                json!({"summary": summary, "scope": scope(tree, index, tree.rows_in(index), tree.map(index, 2.3))}),
            );
        }
        Action::Apps => ("uninst", Request::Apps { sizes: false }),
        Action::ForceRemovalPlan { key } => (
            "uninst",
            Request::Scan {
                key,
                mode: "moderate",
                post: true,
            },
        ),
        Action::Uninstall { key } => ("uninst", Request::Uninstall(key)),
        Action::Clean { session, ids }
            if token(&session) && !ids.is_empty() && ids.iter().all(|id| token(id)) =>
        {
            (
                "uninst",
                Request::Clean {
                    session,
                    items: ids.join(","),
                },
            )
        }
        Action::Restore { session } if token(&session) => ("uninst", Request::Restore(session)),
        Action::Clean { .. } | Action::Restore { .. } => {
            return Err("Некорректный идентификатор операции.".into());
        }
        Action::Orphans => ("uninst", Request::Orphans),
        Action::Quarantine => return Ok(json!(backend::quarantine_sessions())),
        Action::RemoveModule { id } => {
            let module = installed()?
                .into_iter()
                .find(|module| module.id() == id)
                .ok_or("Модуль не установлен.")?;
            module.remove().map_err(|error| error.to_string())?;
            return initialize();
        }
    };
    let module = modules()?
        .into_iter()
        .find(|module| module.id() == id)
        .ok_or("Модуль недоступен.")?;
    let progress = |status| {
        let _ = app.emit("work-progress", status);
    };
    progress(request.status());
    Ok(match request.run(&module, progress)? {
        Response::Volume(summary, tree, rows, tiles) => {
            let data = json!({"summary": summary, "scope": scope(&tree, 0, rows, tiles)});
            workspace.volume = Some((summary, tree));
            data
        }
        Response::DiskRows(rows) => json!(rows),
        Response::Apps(apps) => {
            let sources = app.state::<IconSources>();
            *sources.0.lock().map_err(|error| error.to_string())? = apps
                .iter()
                .filter(|entry| !entry.display_icon.is_empty())
                .map(|entry| (entry.registry_key.clone(), entry.display_icon.clone()))
                .collect();
            let entries: Vec<_> = apps
                .into_iter()
                .map(|app| {
                    json!({
                        "name": app.name,
                        "registry_key": app.registry_key,
                        "publisher": app.publisher,
                        "version": app.version,
                        "install_location": app.install_location,
                        "can_uninstall": !app.uninstall_string.is_empty(),
                        "install_date": app.install_date,
                        "scope": app.scope,
                    })
                })
                .collect();
            json!(entries)
        }
        Response::Scan(scan) => json!(scan),
        Response::Uninstalled(report) => json!(report),
        Response::Report(rows) => json!(rows),
        Response::Orphans(rows) => json!(rows),
    })
}

#[tauri::command]
async fn application_sizes(refresh: bool) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let module = modules()?
            .into_iter()
            .find(|module| module.id() == "uninst")
            .ok_or("Модуль uninst недоступен.")?;
        let apps = backend::list_apps(&module, true, refresh)?;
        let entries: Vec<_> = apps
            .iter()
            .map(|app| {
                json!({
                    "registry_key": app.registry_key,
                    "version": app.version,
                    "install_location": app.install_location,
                    "size_bytes": app.size(),
                    "size_source": app.size_bytes.and(app.size_source.as_deref())
                        .or_else(|| app.size().map(|_| "registry_estimated")),
                    "size_paths": app.size_paths,
                })
            })
            .collect();
        Ok(json!(entries))
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn application_icons(
    sources: State<'_, IconSources>,
) -> Result<std::collections::HashMap<String, String>, String> {
    let sources = sources.0.lock().map_err(|error| error.to_string())?.clone();
    tauri::async_runtime::spawn_blocking(move || extract_icons(sources))
        .await
        .map_err(|error| error.to_string())
}

fn set_taskbar_icon(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    use windows_sys::Win32::{
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{ICON_BIG, LoadIconW, SendMessageW, WM_SETICON},
    };

    // Tauri embeds the application icon as Windows resource 32512.
    const APP_ICON: u16 = 32512;
    let hwnd = window.hwnd()?;
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        if !module.is_null() {
            let icon = LoadIconW(module, usize::from(APP_ICON) as *const u16);
            if !icon.is_null() {
                SendMessageW(hwnd.0, WM_SETICON, ICON_BIG as usize, icon as isize);
            }
        }
    }
    Ok(())
}

fn main() {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--check-launch")) {
        return;
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                set_taskbar_icon(&window)?;
            }
            Ok(())
        })
        .manage(Shared::default())
        .manage(IconSources::default())
        .invoke_handler(tauri::generate_handler![
            initialize,
            execute,
            application_icons,
            application_sizes
        ])
        .run(tauri::generate_context!())
        .expect("Winox could not start");
}
