use super::volume_tree::{FolderRegion, Tile, VolumeTree};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
use winox_gui::Module;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DiskView {
    Overview,
    Folder,
    Files,
    Folders,
    Search,
    Duplicates,
}

#[derive(Clone)]
pub enum Request {
    Disk {
        drive: String,
        view: DiskView,
        value: String,
    },
    Apps {
        sizes: bool,
    },
    Scan {
        key: String,
        mode: &'static str,
        post: bool,
    },
    Uninstall(String),
    Clean {
        session: String,
        items: String,
        permanent: bool,
    },
    Restore(String),
    Orphans,
}

impl Request {
    pub fn status(&self) -> &'static str {
        match self {
            Self::Disk { .. } => "Читаем таблицу файлов NTFS…",
            Self::Apps { sizes: true } => "Измеряем папки приложений…",
            Self::Apps { .. } => "Читаем список приложений…",
            Self::Scan { .. } => "Ищем остатки приложения…",
            Self::Uninstall(_) => "Ожидаем завершения деинсталлятора…",
            Self::Clean { permanent: true, .. } => "Удаляем выбранные элементы без восстановления…",
            Self::Clean { .. } => "Перемещаем выбранные элементы в карантин…",
            Self::Restore(_) => "Восстанавливаем элементы из карантина…",
            Self::Orphans => "Ищем папки без связанного приложения…",
        }
    }

    pub fn run(
        &self,
        module: &Module,
        progress: impl Fn(&'static str),
    ) -> Result<Response, String> {
        match self {
            Self::Disk { drive, view, value } => {
                let mut args = vec![
                    drive.as_str(),
                    "--json-compact",
                    "--top",
                    "100",
                    "--exclude-meta",
                ];
                let pattern;
                match view {
                    DiskView::Overview => {
                        return load_volume(module, drive, progress);
                    }
                    DiskView::Folder => args.extend(["--tree", value, "--depth", "1"]),
                    DiskView::Files => {}
                    DiskView::Folders => args.push("--dirs"),
                    DiskView::Search => {
                        pattern = regex::escape(value);
                        args.extend(["--search", pattern.as_str()]);
                    }
                    DiskView::Duplicates => args.push("--duplicates"),
                }
                let mut rows: Vec<DiskRow> = disk_report(module, &args, |file| {
                    serde_json::from_reader(std::io::BufReader::new(file))
                        .map_err(|error| error.to_string())
                })?;
                if *view == DiskView::Folder && !rows.is_empty() {
                    rows.remove(0);
                }
                if *view == DiskView::Duplicates {
                    rows.retain(|row| row.path.as_bytes().get(1) == Some(&b':'));
                }
                Ok(Response::DiskRows(rows))
            }
            Self::Apps { sizes } => list_apps(module, *sizes, false).map(Response::Apps),
            Self::Scan { key, mode, post } => {
                let mut args = vec!["scan", "--mode", mode, "--json"];
                if *post {
                    args.push("--post");
                }
                args.extend(["--", key]);
                decode(module, &args).map(Response::Scan)
            }
            Self::Uninstall(key) => {
                decode(module, &["uninstall", "--json", "--", key]).map(Response::Uninstalled)
            }
            Self::Clean { session, items, permanent } => {
                let mut args = vec!["clean", session, "--items", items, "--yes", "--json"];
                if *permanent {
                    args.push("--permanent-all");
                }
                let report = clean_report(module, &args)?;
                Ok(Response::Report(report.removed))
            }
            Self::Restore(session) => {
                let report: RestoreReport =
                    decode(module, &["restore", session, "--yes", "--json"])?;
                Ok(Response::Report(report.items))
            }
            Self::Orphans => {
                let result: Orphans = decode(module, &["orphans", "--json"])?;
                Ok(Response::Orphans(result.items))
            }
        }
    }
}

fn load_volume(
    module: &Module,
    drive: &str,
    progress: impl Fn(&'static str),
) -> Result<Response, String> {
    let root = format!("{drive}\\");
    let tree = disk_report(
        module,
        &[drive, "--tree", &root, "--full", "--json-compact"],
        |file| {
            progress("Разбираем отчёт о файлах и папках…");
            VolumeTree::read(file)
                .map_err(|error| format!("Не удалось прочитать дерево NTFS: {error}"))
        },
    )?;
    if tree.root().is_none() {
        return Err("mftree вернула пустое дерево тома.".into());
    }
    let summary = volume_summary(&root, &tree);
    progress("Строим карту размеров…");
    let rows = tree.rows_in(0);
    let (tiles, regions) = tree.layout(0, 3.8);
    Ok(Response::Volume(summary, tree, rows, tiles, regions))
}

pub fn volume_summary(root: &str, tree: &VolumeTree) -> DiskSummary {
    let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
    let (mut total, mut free) = (0, 0);
    let capacity = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            &mut total,
            &mut free,
        )
    } != 0;
    DiskSummary {
        total_bytes: capacity.then_some(total),
        free_bytes: capacity.then_some(free),
        used_bytes: capacity.then_some(total.saturating_sub(free)),
        files: tree.files,
        directories: tree.directories,
    }
}

fn disk_report<T>(
    module: &Module,
    args: &[&str],
    parse: impl FnOnce(fs::File) -> Result<T, String>,
) -> Result<T, String> {
    let temporary = tempfile::tempdir().map_err(|error| error.to_string())?;
    let file = temporary.path().join("disk.json");
    let target = file.to_str().ok_or("Недопустимый путь временного файла.")?;
    let mut args = args.to_vec();
    args.extend(["--output", target]);
    if unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 } {
        run(module, &args)?;
    } else {
        let exit = module.run_elevated(&args).map_err(|error| {
            if error.raw_os_error() == Some(1223) {
                "Сканирование отменено в запросе Windows.".to_owned()
            } else {
                format!("Не удалось запустить mftree: {error}")
            }
        })?;
        if exit != 0 {
            return Err(match exit {
                1 => "Windows не предоставила mftree доступ к таблице файлов.".into(),
                2 => "Том или папка недоступны. Выберите доступный NTFS-том.".into(),
                _ => format!("Сканирование завершилось с ошибкой mftree ({exit})."),
            });
        }
    }
    parse(
        fs::File::open(file)
            .map_err(|error| format!("Не удалось открыть результат сканирования: {error}"))?,
    )
}

fn run(module: &Module, args: &[&str]) -> Result<std::process::Output, String> {
    let output = module.run_args(args).map_err(|error| error.to_string())?;
    check_output(module, output)
}

fn check_output(
    module: &Module,
    output: std::process::Output,
) -> Result<std::process::Output, String> {
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(if detail.trim().is_empty() {
            format!("{} завершилась с кодом {}.", module.id(), output.status)
        } else {
            detail.trim().chars().take(1000).collect()
        });
    }
    Ok(output)
}

fn clean_report(module: &Module, args: &[&str]) -> Result<CleanReport, String> {
    let output = module.run_args(args).map_err(|error| error.to_string())?;
    // uninst returns 4 before changing anything when the selection requires elevation.
    if output.status.code() != Some(4) {
        let output = check_output(module, output)?;
        return serde_json::from_slice(&output.stdout).map_err(|error| error.to_string());
    }

    let temporary = tempfile::tempdir().map_err(|error| error.to_string())?;
    let report = temporary.path().join("uninst-clean.json");
    let path = report
        .to_str()
        .ok_or("Недопустимый путь временного файла.")?;
    let mut args = args.to_vec();
    args.extend(["--output", path]);
    let exit = module.run_elevated(&args).map_err(|error| {
        if error.raw_os_error() == Some(1223) {
            "Очистка отменена в запросе Windows.".to_owned()
        } else {
            format!("Не удалось запустить очистку с правами администратора: {error}")
        }
    })?;
    if exit != 0 {
        return Err(format!(
            "Очистка с правами администратора завершилась с кодом {exit}."
        ));
    }
    let report = fs::File::open(report).map_err(|error| error.to_string())?;
    serde_json::from_reader(report).map_err(|error| error.to_string())
}

fn decode<T: serde::de::DeserializeOwned>(module: &Module, args: &[&str]) -> Result<T, String> {
    let output = run(module, args)?;
    let bytes = output
        .stdout
        .strip_prefix(&[0xef, 0xbb, 0xbf])
        .unwrap_or(&output.stdout);
    serde_json::from_slice(bytes)
        .or_else(|error| {
            // An interactive third-party uninstaller may write before uninst's report.
            if args.first() == Some(&"uninstall") {
                for (index, line) in bytes.windows(2).enumerate() {
                    if line == b"\n{"
                        && let Ok(value) = serde_json::from_slice(&bytes[index + 1..])
                    {
                        return Ok(value);
                    }
                }
            }
            Err(error)
        })
        .map_err(|error| format!("Не удалось прочитать данные {}: {error}", module.id()))
}

pub enum Response {
    Volume(
        DiskSummary,
        VolumeTree,
        Vec<DiskRow>,
        Vec<Tile>,
        Vec<FolderRegion>,
    ),
    DiskRows(Vec<DiskRow>),
    Apps(Vec<ApplicationRow>),
    Scan(Scan),
    Uninstalled(UninstallReport),
    Report(Vec<OperationRow>),
    Orphans(Vec<Orphan>),
}

#[derive(Serialize)]
pub struct DiskSummary {
    pub total_bytes: Option<u64>,
    pub free_bytes: Option<u64>,
    pub used_bytes: Option<u64>,
    pub files: u64,
    pub directories: u64,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct DiskRow {
    pub path: String,
    pub size: u64,
    pub is_dir: bool,
}

#[derive(Deserialize)]
struct AppList {
    apps: Vec<ApplicationRow>,
}

pub fn list_apps(
    module: &Module,
    sizes: bool,
    refresh_sizes: bool,
) -> Result<Vec<ApplicationRow>, String> {
    let mut args = vec!["list", "--json"];
    if sizes {
        args.push("--sizes");
        if refresh_sizes {
            args.push("--refresh-sizes");
        }
    }

    let mut list: AppList = decode(module, &args)?;
    list.apps.sort_by_cached_key(|app| app.name.to_lowercase());
    Ok(list.apps)
}

#[cfg(debug_assertions)]
pub fn preview_apps(file: &Path) -> Vec<ApplicationRow> {
    fs::File::open(file)
        .ok()
        .and_then(|file| serde_json::from_reader::<_, AppList>(std::io::BufReader::new(file)).ok())
        .map_or_else(Vec::new, |list| list.apps)
}

#[derive(Deserialize, Serialize)]
pub struct ApplicationRow {
    pub name: String,
    pub registry_key: String,
    pub publisher: String,
    pub version: String,
    pub install_location: String,
    pub uninstall_string: String,
    pub size_bytes: Option<u64>,
    #[serde(default)]
    pub size_source: Option<String>,
    #[serde(default)]
    pub size_paths: Vec<ApplicationSizePath>,
    pub estimated_kb: u64,
    #[serde(default)]
    pub install_date: String,
    #[serde(default)]
    pub display_icon: String,
    pub scope: String,
}

#[derive(Deserialize, Serialize)]
pub struct ApplicationSizePath {
    pub path: String,
    pub size_bytes: u64,
    pub role: String,
}

impl ApplicationRow {
    pub fn size(&self) -> Option<u64> {
        self.size_bytes
            .or_else(|| (self.estimated_kb > 0).then(|| self.estimated_kb.saturating_mul(1024)))
    }
}

#[derive(Deserialize, Serialize)]
pub struct Scan {
    pub session: String,
    pub target: String,
    pub items: Vec<Leftover>,
}

#[derive(Deserialize, Serialize)]
pub struct Leftover {
    pub id: String,
    pub path: String,
    pub kind: String,
    pub confidence: String,
    pub reason: String,
    pub removable: bool,
    pub blocked: bool,
    #[serde(default)]
    pub blocked_reason: String,
}

#[derive(Deserialize, Serialize)]
pub struct UninstallReport {
    pub app: String,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub still_installed: bool,
    pub session_id: Option<String>,
    pub leftovers: Vec<Leftover>,
    pub warning: Option<String>,
}

#[derive(Deserialize)]
struct CleanReport {
    removed: Vec<OperationRow>,
}

#[derive(Deserialize)]
struct RestoreReport {
    items: Vec<OperationRow>,
}

#[derive(Deserialize, Serialize)]
pub struct OperationRow {
    pub id: Option<String>,
    pub path: String,
    pub status: String,
    pub detail: String,
}

#[derive(Deserialize)]
struct Orphans {
    items: Vec<Orphan>,
}

#[derive(Deserialize, Serialize)]
pub struct Orphan {
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Deserialize, Serialize)]
pub struct Quarantine {
    #[serde(rename = "id")]
    pub session: String,
    pub target_name: String,
    pub created: String,
}

pub fn quarantine_sessions() -> Vec<Quarantine> {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return Vec::new();
    };
    let root = Path::new(&local).join("uninst");
    let Ok(entries) = fs::read_dir(root.join("quarantine")) else {
        return Vec::new();
    };
    let mut sessions: Vec<Quarantine> = entries
        .flatten()
        .filter_map(|entry| {
            let id = entry.file_name().into_string().ok()?;
            if id.len() != 11
                || !id.starts_with('s')
                || !id.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
            {
                return None;
            }
            let manifest = fs::read(entry.path().join("manifest.json")).ok()?;
            let manifest: serde_json::Value = serde_json::from_slice(&manifest).ok()?;
            if !manifest["entries"]
                .as_array()?
                .iter()
                .any(|entry| entry["restored"] == false)
            {
                return None;
            }
            let session = fs::read(root.join("sessions").join(format!("{id}.json"))).ok()?;
            let session: Quarantine = serde_json::from_slice(&session).ok()?;
            (session.session == id).then_some(session)
        })
        .collect();
    sessions.sort_by(|left, right| right.created.cmp(&left.created));
    sessions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "downloads the pinned releases to check the desktop data contract"]
    fn portable_releases_supply_desktop_data() -> Result<(), String> {
        let [mftree, uninst] = winox_gui::portable_modules();
        let Response::Apps(apps) = (Request::Apps { sizes: false }).run(&uninst, |_| {})? else {
            panic!("expected application records");
        };
        assert!(
            apps.iter()
                .all(|app| !app.name.is_empty() && !app.registry_key.is_empty())
        );
        if unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 } {
            let drive = std::env::var("SystemDrive").map_err(|error| error.to_string())?;
            let Response::Volume(summary, ..) = (Request::Disk {
                drive,
                view: DiskView::Overview,
                value: String::new(),
            })
            .run(&mftree, |_| {})?
            else {
                panic!("expected NTFS volume summary");
            };
            assert!(summary.files > 0);
        }
        Ok(())
    }
}
