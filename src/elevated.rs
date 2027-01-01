use std::{io, os::windows::ffi::OsStrExt, path::Path};
use windows_sys::Win32::{
    Foundation::{CloseHandle, WAIT_OBJECT_0},
    System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
    UI::{
        Shell::{SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
        WindowsAndMessaging::SW_HIDE,
    },
};

pub(crate) fn run(executable: &Path, args: &[&str]) -> io::Result<u32> {
    let file: Vec<u16> = executable.as_os_str().encode_wide().chain([0]).collect();
    let verb: Vec<u16> = "runas".encode_utf16().chain([0]).collect();
    let parameters: Vec<u16> = args
        .iter()
        .map(|arg| quote(arg))
        .collect::<Vec<_>>()
        .join(" ")
        .encode_utf16()
        .chain([0])
        .collect();
    let mut launch = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: verb.as_ptr(),
        lpFile: file.as_ptr(),
        lpParameters: parameters.as_ptr(),
        nShow: SW_HIDE,
        ..Default::default()
    };
    if unsafe { ShellExecuteExW(&mut launch) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let handle = launch.hProcess;
    if handle.is_null() {
        return Err(io::Error::other(
            "Windows did not return the elevated process handle",
        ));
    }
    let mut exit = 0;
    let result = if unsafe { WaitForSingleObject(handle, INFINITE) } != WAIT_OBJECT_0
        || unsafe { GetExitCodeProcess(handle, &mut exit) } == 0
    {
        Err(io::Error::last_os_error())
    } else {
        Ok(exit)
    };
    unsafe { CloseHandle(handle) };
    result
}

fn quote(value: &str) -> String {
    let mut result = String::from("\"");
    let mut slashes = 0;
    for ch in value.chars() {
        if ch == '\\' {
            slashes += 1;
            continue;
        }
        let count = if ch == '"' { slashes * 2 + 1 } else { slashes };
        result.extend(std::iter::repeat_n('\\', count));
        slashes = 0;
        result.push(ch);
    }
    result.extend(std::iter::repeat_n('\\', slashes * 2));
    result.push('"');
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quotes_drive_root_and_paths_with_spaces() {
        assert_eq!(quote(r"C:\"), r#""C:\\""#);
        assert_eq!(
            quote(r"C:\Program Files\Winox"),
            r#""C:\Program Files\Winox""#
        );
        assert_eq!(quote("a\"b"), r#""a\"b""#);
    }
}
