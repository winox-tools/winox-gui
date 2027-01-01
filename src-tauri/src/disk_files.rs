use super::Shared;
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsStr,
    io,
    os::windows::ffi::OsStrExt,
    path::{Component, Path, Prefix},
    ptr::null,
};
use tauri::{State, WebviewWindow};
use windows_sys::Win32::{
    Storage::FileSystem::MoveFileExW,
    UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileAction {
    Open,
    Reveal,
    Rename,
    Recycle,
}

fn validate_path(path: &Path) -> Result<(), String> {
    let mut components = path.components();
    if !matches!(components.next(), Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_)))
        || components.next() != Some(Component::RootDir)
        || path.file_name().is_none()
        || !components.all(|part| matches!(part, Component::Normal(_)))
        || path.as_os_str().encode_wide().any(|unit| unit == 0)
    {
        return Err("invalidFilePath".into());
    }
    Ok(())
}

pub(super) fn wide(value: impl AsRef<OsStr>) -> Vec<u16> {
    value.as_ref().encode_wide().chain([0]).collect()
}

#[tauri::command]
pub async fn show_file_context_menu(
    window: WebviewWindow,
    language: String,
    path: String,
) -> Result<Option<FileAction>, String> {
    validate_path(Path::new(&path))?;
    tauri::async_runtime::spawn_blocking(move || {
        let (send, receive) = std::sync::mpsc::sync_channel(1);
        let owner = window.clone();
        window
            .run_on_main_thread(move || {
                let result = owner
                    .hwnd()
                    .map_err(|error| error.to_string())
                    .and_then(|hwnd| {
                        super::shell_menu::popup(hwnd, &path, language == "ru")
                            .map_err(|error| error.to_string())
                    });
                let _ = send.send(result);
            })
            .map_err(|error| error.to_string())?;
        receive.recv().map_err(|error| error.to_string())?
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn disk_file_action(
    action: FileAction,
    path: String,
    name: Option<String>,
    state: State<'_, Shared>,
) -> Result<bool, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        validate_path(Path::new(&path))?;
        let target = Path::new(&path);
        let name = name.as_deref().unwrap_or_default();
        let changed = match action {
            FileAction::Open => {
                shell_open(target.as_os_str(), None)?;
                Ok(false)
            }
            FileAction::Reveal => {
                let args = format!("/select,\"{}\"", target.display());
                shell_open(OsStr::new("explorer.exe"), Some(&args))?;
                Ok(false)
            }
            FileAction::Rename => rename(target, name),
            FileAction::Recycle => recycle(target),
        }?;
        if changed {
            let mut workspace = shared.lock().map_err(|error| error.to_string())?;
            if let Some((summary, tree)) = &mut workspace.volume {
                match action {
                    FileAction::Rename => tree.rename_path(&path, name),
                    FileAction::Recycle => tree.remove_path(&path),
                    _ => {}
                }
                let root = format!("{}\\", tree.row(0).path.trim_end_matches(['\\', '/']));
                *summary = super::backend::volume_summary(&root, tree);
            }
        }
        Ok(changed)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn shell_open(item: &OsStr, args: Option<&str>) -> Result<(), String> {
    let item = wide(item);
    let params = args.map(wide);
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            null(),
            item.as_ptr(),
            params.as_ref().map_or(null(), |value| value.as_ptr()),
            null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        return Err(io::Error::from_raw_os_error(result as i32).to_string());
    }
    Ok(())
}

fn rename(path: &Path, name: &str) -> Result<bool, String> {
    if name.is_empty()
        || name.ends_with(['.', ' '])
        || name
            .chars()
            .any(|ch| ch.is_control() || "<>:\"/\\|?*".contains(ch))
    {
        return Err("invalidFileName".into());
    }
    if path.file_name() == Some(OsStr::new(name)) {
        return Ok(false);
    }
    let source = wide(path);
    let destination = wide(path.with_file_name(name));
    if unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), 0) } == 0 {
        return Err(io::Error::last_os_error().to_string());
    }
    Ok(true)
}

fn recycle(path: &Path) -> Result<bool, String> {
    use windows::{
        Win32::{
            System::Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize,
            },
            UI::Shell::{
                FOF_ALLOWUNDO, FOF_WANTNUKEWARNING, FOFX_RECYCLEONDELETE, FileOperation,
                IFileOperation, IShellItem, SHCreateItemFromParsingName,
            },
        },
        core::PCWSTR,
    };

    let path = wide(path);
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|error| error.to_string())?;
        let result = (|| -> windows::core::Result<bool> {
            let operation: IFileOperation =
                CoCreateInstance(&FileOperation, None, CLSCTX_INPROC_SERVER)?;
            operation
                .SetOperationFlags(FOF_ALLOWUNDO | FOFX_RECYCLEONDELETE | FOF_WANTNUKEWARNING)?;
            let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None)?;
            operation.DeleteItem(&item, None)?;
            operation.PerformOperations()?;
            Ok(!operation.GetAnyOperationsAborted()?.as_bool())
        })();
        CoUninitialize();
        result.map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_keeps_existing_files_and_rejects_paths_as_names() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("old.txt");
        let existing = directory.path().join("existing.txt");
        std::fs::write(&source, "first").unwrap();
        std::fs::write(&existing, "second").unwrap();

        assert!(rename(&source, r"..\other.txt").is_err());
        assert!(rename(&source, "existing.txt").is_err());
        assert_eq!(std::fs::read_to_string(existing).unwrap(), "second");
        assert!(rename(&source, "new.txt").unwrap());
        assert_eq!(
            std::fs::read_to_string(directory.path().join("new.txt")).unwrap(),
            "first"
        );
    }
}
