extern crate winox_core as winox_gui;

mod app_icons;
#[path = "../../src/backend.rs"]
mod backend;
mod disk_files;
mod shell_menu;
#[path = "../../src/volume_tree.rs"]
mod volume_tree;

use app_icons::{IconSources, extract_icons};
use backend::{DiskSummary, DiskView, Request, Response};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, State};
use volume_tree::{FolderRegion, Tile, VolumeTree};
use winox_gui::{
    Module, discover_modules, modules_directory, portable_modules, portable_modules_beside,
};

#[derive(Default)]
struct Workspace {
    volume: Option<(DiskSummary, VolumeTree)>,
}

type Shared = Arc<Mutex<Workspace>>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Product {
    Mftree,
    Uninst,
}

impl Product {
    fn module_id(self) -> &'static str {
        match self {
            Self::Mftree => "mftree",
            Self::Uninst => "uninst",
        }
    }

    fn allows(self, action: &Action) -> bool {
        match action {
            Action::Volume { .. } | Action::DiskRows { .. } | Action::Folder { .. } => {
                self == Self::Mftree
            }
            Action::RemoveModule { id } => id == self.module_id(),
            _ => self == Self::Uninst,
        }
    }
}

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

fn module_for(product: Product) -> Result<Module, String> {
    let id = product.module_id();
    if let Some(module) = installed()?.into_iter().find(|module| module.id() == id) {
        return Ok(module);
    }
    let portable = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(portable_modules_beside))
        .unwrap_or_else(portable_modules);
    portable
        .into_iter()
        .find(|module| module.id() == id)
        .ok_or_else(|| "Модуль недоступен.".to_owned())
}

fn drives() -> Vec<String> {
    let mask = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
    (0..26)
        .filter(|index| mask & (1 << index) != 0)
        .map(|index| format!("{}:", char::from(b'A' + index)))
        .collect()
}

#[tauri::command]
fn initialize(product: State<'_, Product>) -> Result<Value, String> {
    configuration(*product)
}

fn configuration(product: Product) -> Result<Value, String> {
    let module = module_for(product)?;
    Ok(json!({
        "drives": if product == Product::Mftree { drives() } else { Vec::new() },
        "systemDrive": std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()),
        "modules": [{"id": module.id(), "installed": module.is_installed(), "description": module.description()}],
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

fn scope(
    tree: &VolumeTree,
    index: usize,
    rows: Vec<backend::DiskRow>,
    tiles: Vec<Tile>,
    regions: Vec<FolderRegion>,
) -> Value {
    let entries: Vec<_> = tiles
        .into_iter()
        .map(|tile| {
            json!({
                "x": tile.rect.x, "y": tile.rect.y,
                "width": tile.rect.width, "height": tile.rect.height,
                "bytes": tile.bytes, "count": tile.count, "parent": tree.row(tile.parent).path,
                "row": tile.entry.map(|entry| tree.row(entry)),
            })
        })
        .collect();
    let rows: Vec<_> = rows.into_iter().zip(tree.counts_in(index)).map(|(row, (files, folders))| {
        json!({"path": row.path, "size": row.size, "is_dir": row.is_dir, "files": files, "folders": folders})
    }).collect();
    let regions: Vec<_> = regions
        .into_iter()
        .map(|region| {
            let row = tree.row(region.entry);
            json!({"rect": region.rect, "path": row.path, "size": row.size, "parent": tree.row(region.parent).path})
        })
        .collect();

    json!({"path": tree.row(index).path, "rows": rows, "tiles": entries, "regions": regions})
}

#[tauri::command]
async fn execute(
    action: Action,
    app: tauri::AppHandle,
    state: State<'_, Shared>,
    product: State<'_, Product>,
) -> Result<Value, String> {
    let product = *product;
    if !product.allows(&action) {
        return Err("Действие недоступно в этом приложении Winox.".into());
    }
    let shared = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || perform(action, &app, &shared, product))
        .await
        .map_err(|error| error.to_string())?
}

fn perform(
    action: Action,
    app: &tauri::AppHandle,
    shared: &Shared,
    product: Product,
) -> Result<Value, String> {
    let mut workspace = shared
        .try_lock()
        .map_err(|_| "Дождитесь завершения текущей операции.")?;
    let request = match action {
        Action::Volume { drive } => disk_request(drive, DiskView::Overview, String::new())?,
        Action::DiskRows { drive, view, value } => disk_request(
            drive,
            match view {
                RowsView::Files => DiskView::Files,
                RowsView::Folders => DiskView::Folders,
                RowsView::Search => DiskView::Search,
                RowsView::Duplicates => DiskView::Duplicates,
            },
            value,
        )?,
        Action::Folder { path } => {
            let (summary, tree) = workspace
                .volume
                .as_ref()
                .ok_or("Сначала просканируйте том.")?;
            let index = tree
                .find(&path)
                .filter(|&index| tree.row(index).is_dir)
                .ok_or("Папка отсутствует в дереве тома.")?;
            let (tiles, regions) = tree.layout(index, 3.8);
            return Ok(
                json!({"summary": summary, "scope": scope(tree, index, tree.rows_in(index), tiles, regions)}),
            );
        }
        Action::Apps => Request::Apps { sizes: false },
        Action::ForceRemovalPlan { key } => Request::Scan {
            key,
            mode: "moderate",
            post: true,
        },
        Action::Uninstall { key } => Request::Uninstall(key),
        Action::Clean { session, ids }
            if token(&session) && !ids.is_empty() && ids.iter().all(|id| token(id)) =>
        {
            Request::Clean {
                session,
                items: ids.join(","),
            }
        }
        Action::Restore { session } if token(&session) => Request::Restore(session),
        Action::Clean { .. } | Action::Restore { .. } => {
            return Err("Некорректный идентификатор операции.".into());
        }
        Action::Orphans => Request::Orphans,
        Action::Quarantine => return Ok(json!(backend::quarantine_sessions())),
        Action::RemoveModule { id } => {
            let module = installed()?
                .into_iter()
                .find(|module| module.id() == id)
                .ok_or("Модуль не установлен.")?;
            module.remove().map_err(|error| error.to_string())?;
            return configuration(product);
        }
    };
    let module = module_for(product)?;
    let progress = |status| {
        let _ = app.emit("work-progress", status);
    };
    progress(request.status());
    Ok(match request.run(&module, progress)? {
        Response::Volume(summary, tree, rows, tiles, regions) => {
            let data = json!({"summary": summary, "scope": scope(&tree, 0, rows, tiles, regions)});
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
        let module = module_for(Product::Uninst)?;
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

pub fn run(context: tauri::Context<tauri::Wry>, product: Product) -> tauri::Result<()> {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--check-launch")) {
        return Ok(());
    }
    let builder = tauri::Builder::default()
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
        .manage(product);
    let builder = match product {
        Product::Mftree => builder.invoke_handler(tauri::generate_handler![
            initialize,
            execute,
            disk_files::show_file_context_menu,
            disk_files::disk_file_action
        ]),
        Product::Uninst => {
            builder
                .manage(IconSources::default())
                .invoke_handler(tauri::generate_handler![
                    initialize,
                    execute,
                    application_icons,
                    application_sizes
                ])
        }
    };
    builder.run(context)
}
