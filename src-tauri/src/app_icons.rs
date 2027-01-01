use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::{
    collections::HashMap,
    ffi::OsString,
    os::windows::ffi::OsStringExt,
    path::{Component, Path, Prefix},
    ptr::null_mut,
    sync::Mutex,
};
use windows_sys::Win32::{
    Graphics::Gdi::{
        BITMAPINFO, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject,
        GdiFlush, SelectObject,
    },
    Storage::FileSystem::GetDriveTypeW,
    System::{Environment::ExpandEnvironmentStringsW, WindowsProgramming::DRIVE_FIXED},
    UI::WindowsAndMessaging::{DI_NORMAL, DestroyIcon, DrawIconEx, HICON, PrivateExtractIconsW},
};

const SIZE: i32 = 32;
const PIXEL_BYTES: usize = SIZE as usize * SIZE as usize * 4;

#[derive(Default)]
pub struct IconSources(pub Mutex<Vec<(String, String)>>);

pub fn extract_icons(sources: Vec<(String, String)>) -> HashMap<String, String> {
    let mut cache = HashMap::new();
    sources
        .into_iter()
        .filter_map(|(key, source)| {
            let icon = cache
                .entry(source.clone())
                .or_insert_with(|| extract_icon(&source));
            icon.as_ref().map(|icon| (key, icon.clone()))
        })
        .collect()
}

fn extract_icon(source: &str) -> Option<String> {
    let (path, index) = source
        .rsplit_once(',')
        .and_then(|(path, index)| Some((path, index.trim().parse::<i32>().ok()?)))
        .unwrap_or((source, 0));
    let path = path.trim().trim_matches('"');
    if path.is_empty() || path.contains('\0') {
        return None;
    }

    let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
    let required = unsafe { ExpandEnvironmentStringsW(path.as_ptr(), null_mut(), 0) };
    if required == 0 || required > 32768 {
        return None;
    }
    let mut expanded = vec![0; required as usize];
    let length =
        unsafe { ExpandEnvironmentStringsW(path.as_ptr(), expanded.as_mut_ptr(), required) };
    if length == 0 || length > required {
        return None;
    }

    let path = OsString::from_wide(&expanded[..length as usize - 1]);
    let path = Path::new(&path);
    let mut components = path.components();
    let Some(Component::Prefix(prefix)) = components.next() else {
        return None;
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return None;
    };
    if components.next() != Some(Component::RootDir) {
        return None;
    }
    let root = [u16::from(letter), b':' as u16, b'\\' as u16, 0];
    if unsafe { GetDriveTypeW(root.as_ptr()) } != DRIVE_FIXED {
        return None;
    }
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    if !matches!(extension.as_str(), "ico" | "exe" | "dll" | "cpl" | "icl") {
        return None;
    }

    let mut icon = null_mut();
    let count = unsafe {
        PrivateExtractIconsW(
            expanded.as_ptr(),
            index,
            SIZE,
            SIZE,
            &mut icon,
            null_mut(),
            1,
            0,
        )
    };
    if count != 1 || icon.is_null() {
        return None;
    }
    let pixels = icon_pixels(icon);
    unsafe { DestroyIcon(icon) };
    let pixels = pixels?;
    let mut encoded = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut encoded, SIZE as u32, SIZE as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .ok()?
            .write_image_data(&pixels)
            .ok()?;
    }
    Some(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(encoded)
    ))
}

fn icon_pixels(icon: HICON) -> Option<Vec<u8>> {
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return None;
        }
        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = size_of_val(&info.bmiHeader) as u32;
        info.bmiHeader.biWidth = SIZE;
        info.bmiHeader.biHeight = -SIZE;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bitmap.is_null() {
            DeleteDC(dc);
            return None;
        }
        let previous = SelectObject(dc, bitmap);
        let draw = |background| {
            let buffer = std::slice::from_raw_parts_mut(bits.cast::<u8>(), PIXEL_BYTES);
            buffer.fill(background);
            if DrawIconEx(dc, 0, 0, icon, SIZE, SIZE, 0, null_mut(), DI_NORMAL) == 0 {
                return None;
            }
            GdiFlush();
            Some(buffer.to_vec())
        };

        // Compositing over two backgrounds recovers alpha for icons that use a mask.
        let pixels = draw(0).zip(draw(255)).map(|(black, white)| {
            black
                .chunks_exact(4)
                .zip(white.chunks_exact(4))
                .flat_map(|(black, white)| {
                    let alpha = 255 - white[0].saturating_sub(black[0]);
                    let channel =
                        |value| (u16::from(value) * 255 / u16::from(alpha.max(1))).min(255) as u8;
                    [
                        channel(black[2]),
                        channel(black[1]),
                        channel(black[0]),
                        alpha,
                    ]
                })
                .collect()
        });
        SelectObject(dc, previous);
        DeleteObject(bitmap);
        DeleteDC(dc);
        pixels
    }
}
