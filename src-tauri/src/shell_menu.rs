use super::disk_files::{FileAction, wide};
use std::mem::size_of;
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::{
            Com::CoTaskMemFree,
            Ole::{OleInitialize, OleUninitialize},
        },
        UI::{
            Shell::{
                CMF_CANRENAME, CMINVOKECOMMANDINFO, DefSubclassProc, GCS_VERBW, IContextMenu,
                IContextMenu2, IContextMenu3, IShellFolder, RemoveWindowSubclass, SHBindToParent,
                SHParseDisplayName, SetWindowSubclass,
            },
            WindowsAndMessaging::{
                AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, MF_SEPARATOR, MF_STRING,
                SW_SHOWNORMAL, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_DRAWITEM,
                WM_INITMENUPOPUP, WM_MEASUREITEM, WM_MENUCHAR,
            },
        },
    },
    core::{Interface, PCSTR, PCWSTR, PSTR},
};

const FIRST_SHELL_COMMAND: u32 = 1;
const LAST_SHELL_COMMAND: u32 = 0x6fff;
const REVEAL_COMMAND: u32 = 0x7000;
const MENU_SUBCLASS: usize = 0x57494e4f;

pub fn popup(owner: HWND, path: &str, russian: bool) -> windows::core::Result<Option<FileAction>> {
    unsafe {
        OleInitialize(None)?;
        let result = show(owner, path, russian);
        OleUninitialize();
        result
    }
}

unsafe fn show(
    owner: HWND,
    path: &str,
    russian: bool,
) -> windows::core::Result<Option<FileAction>> {
    let path = wide(path);
    let mut pidl = std::ptr::null_mut();
    unsafe {
        SHParseDisplayName(PCWSTR(path.as_ptr()), None, &mut pidl, 0, None)?;
        let result = (|| {
            let mut child = std::ptr::null_mut();
            let folder: IShellFolder = SHBindToParent(pidl, Some(&mut child))?;
            let context: IContextMenu = folder.GetUIObjectOf(owner, &[child], None)?;
            let menu = CreatePopupMenu()?;
            let result = (|| {
                context
                    .QueryContextMenu(
                        menu,
                        0,
                        FIRST_SHELL_COMMAND,
                        LAST_SHELL_COMMAND,
                        CMF_CANRENAME,
                    )
                    .ok()?;
                let label = wide(if russian {
                    "Показать в Проводнике"
                } else {
                    "Show in File Explorer"
                });
                AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null())?;
                AppendMenuW(
                    menu,
                    MF_STRING,
                    REVEAL_COMMAND as usize,
                    PCWSTR(label.as_ptr()),
                )?;

                let mut cursor = POINT::default();
                GetCursorPos(&mut cursor)?;
                let handlers = MenuHandlers {
                    menu3: context.cast().ok(),
                    menu2: context.cast().ok(),
                };
                SetWindowSubclass(
                    owner,
                    Some(menu_messages),
                    MENU_SUBCLASS,
                    &handlers as *const _ as usize,
                )
                .ok()?;
                let command = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    cursor.x,
                    cursor.y,
                    None,
                    owner,
                    None,
                )
                .0 as u32;
                let _ = RemoveWindowSubclass(owner, Some(menu_messages), MENU_SUBCLASS);
                match command {
                    0 => Ok(None),
                    REVEAL_COMMAND => Ok(Some(FileAction::Reveal)),
                    FIRST_SHELL_COMMAND..=LAST_SHELL_COMMAND => {
                        invoke(owner, &context, command - FIRST_SHELL_COMMAND)
                    }
                    _ => Ok(None),
                }
            })();
            let _ = DestroyMenu(menu);
            result
        })();
        CoTaskMemFree(Some(pidl.cast()));
        result
    }
}

unsafe fn invoke(
    owner: HWND,
    context: &IContextMenu,
    command: u32,
) -> windows::core::Result<Option<FileAction>> {
    let mut name = [0u16; 64];
    unsafe {
        if context
            .GetCommandString(
                command as usize,
                GCS_VERBW,
                None,
                PSTR(name.as_mut_ptr().cast()),
                name.len() as u32,
            )
            .is_ok()
        {
            let len = name
                .iter()
                .position(|&unit| unit == 0)
                .unwrap_or(name.len());
            match String::from_utf16_lossy(&name[..len])
                .to_ascii_lowercase()
                .as_str()
            {
                "rename" => return Ok(Some(FileAction::Rename)),
                "delete" => return Ok(Some(FileAction::Recycle)),
                _ => {}
            }
        }
        let info = CMINVOKECOMMANDINFO {
            cbSize: size_of::<CMINVOKECOMMANDINFO>() as u32,
            hwnd: owner,
            lpVerb: PCSTR(command as usize as *const u8),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        context.InvokeCommand(&info)?;
    }
    Ok(None)
}

struct MenuHandlers {
    menu3: Option<IContextMenu3>,
    menu2: Option<IContextMenu2>,
}

unsafe extern "system" fn menu_messages(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    unsafe {
        if matches!(
            message,
            WM_INITMENUPOPUP | WM_DRAWITEM | WM_MEASUREITEM | WM_MENUCHAR
        ) {
            let handlers = &*(data as *const MenuHandlers);
            if let Some(menu) = &handlers.menu3 {
                let mut result = LRESULT(0);
                if menu
                    .HandleMenuMsg2(message, wparam, lparam, Some(&mut result))
                    .is_ok()
                {
                    return result;
                }
            } else if let Some(menu) = &handlers.menu2 {
                if message != WM_MENUCHAR && menu.HandleMenuMsg(message, wparam, lparam).is_ok() {
                    return LRESULT(0);
                }
            }
        }
        DefSubclassProc(hwnd, message, wparam, lparam)
    }
}
