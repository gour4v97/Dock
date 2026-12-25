#[tauri::command]
pub async fn extract_icon_data_url(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || extract_icon_data_url_blocking(path))
        .await
        .map_err(|error| format!("Icon task failed: {error}"))?
}

fn extract_icon_data_url_blocking(path: String) -> Result<String, String> {
    use base64::{engine::general_purpose, Engine as _};
    let png = extract_icon_png_bytes(&path)?;
    Ok(format!(
        "data:image/png;base64,{}",
        general_purpose::STANDARD.encode(png)
    ))
}

pub fn save_icon_png_for_path(path: &str, dest: &std::path::Path) -> Result<(), String> {
    let png = extract_icon_png_bytes(path)?;
    write_bytes_atomic(dest, &png)
}

pub fn encode_bgra_to_png_file(
    width: u32,
    height: u32,
    bgra: &[u8],
    dest: &std::path::Path,
) -> Result<(), String> {
    use image::{DynamicImage, ImageFormat, RgbaImage};
    use std::io::Cursor;

    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "Icon dimensions overflow".to_string())?;
    if bgra.len() < expected {
        return Err("Icon pixel buffer too short".to_string());
    }

    let mut rgba = Vec::with_capacity(expected);
    let mut has_alpha = false;

    for pixel in bgra[..expected].chunks_exact(4) {
        let b = pixel[0];
        let g = pixel[1];
        let r = pixel[2];
        let a = pixel[3];
        if a > 0 {
            has_alpha = true;
        }
        rgba.push(r);
        rgba.push(g);
        rgba.push(b);
        rgba.push(a);
    }

    if !has_alpha {
        for pixel in rgba.chunks_exact_mut(4) {
            if pixel[0] != 0 || pixel[1] != 0 || pixel[2] != 0 {
                pixel[3] = 255;
            }
        }
    }

    let image = RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| "Could not create PNG image from icon pixels".to_string())?;
    let mut cursor = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image)
        .write_to(&mut cursor, ImageFormat::Png)
        .map_err(|error| format!("Could not encode icon PNG: {error}"))?;
    write_bytes_atomic(dest, &cursor.into_inner())
}

fn write_bytes_atomic(dest: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Could not create cache dir: {e}"))?;
    }
    let tmp = dest.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(|e| format!("Could not write temp icon: {e}"))?;
    if std::fs::rename(&tmp, dest).is_err() {
        let _ = std::fs::remove_file(dest);
        std::fs::rename(&tmp, dest).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("Could not finalize cached icon: {e}")
        })?;
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn extract_icon_png_bytes(_path: &str) -> Result<Vec<u8>, String> {
    Err("Icon extraction is only supported on Windows".to_string())
}

#[cfg(target_os = "windows")]
pub fn extract_icon_png_bytes(path: &str) -> Result<Vec<u8>, String> {
    use image::{DynamicImage, ImageFormat, RgbaImage};
    use std::{
        ffi::OsStr,
        io::Cursor,
        mem::{size_of, zeroed},
        os::windows::ffi::OsStrExt,
        ptr::null_mut,
    };
    use windows_sys::Win32::{
        Graphics::Gdi::{
            CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject,
            BITMAPINFO, BI_RGB, DIB_RGB_COLORS,
        },
        System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED},
        UI::{
            Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON},
            WindowsAndMessaging::{
                DestroyIcon, DrawIconEx, PrivateExtractIconsW, DI_NORMAL, HICON,
            },
        },
    };

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    const ICON_SIZE: i32 = 64;

    let cleaned = path.trim().trim_matches('"');
    if cleaned.is_empty() {
        return Err("Empty icon path".to_string());
    }

    let wide_path: Vec<u16> = OsStr::new(cleaned).encode_wide().chain(Some(0)).collect();

    unsafe {
        // Shell icon extraction for .lnk shortcuts requires COM on worker threads.
        let hr = CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED as u32);
        let _com = ComGuard(hr == 0 || hr == 1);

        let mut hicon: HICON = null_mut();
        let mut icon_id: u32 = 0;
        let extracted = PrivateExtractIconsW(
            wide_path.as_ptr(),
            0,
            ICON_SIZE,
            ICON_SIZE,
            &mut hicon,
            &mut icon_id,
            1,
            0,
        );

        if extracted == 0 || extracted == u32::MAX || hicon.is_null() {
            let mut shell_info: SHFILEINFOW = zeroed();
            let result = SHGetFileInfoW(
                wide_path.as_ptr(),
                0,
                &mut shell_info,
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON,
            );
            if result != 0 {
                hicon = shell_info.hIcon;
            }
        }

        if hicon.is_null() {
            return Err(format!("Could not extract icon for \"{cleaned}\""));
        }

        let memory_dc = CreateCompatibleDC(null_mut());

        if memory_dc.is_null() {
            let _ = DestroyIcon(hicon);
            return Err("Could not create memory device context".to_string());
        }

        let mut bitmap_info: BITMAPINFO = zeroed();
        bitmap_info.bmiHeader.biSize =
            size_of::<windows_sys::Win32::Graphics::Gdi::BITMAPINFOHEADER>() as u32;
        bitmap_info.bmiHeader.biWidth = ICON_SIZE;
        bitmap_info.bmiHeader.biHeight = -ICON_SIZE; // top-down DIB
        bitmap_info.bmiHeader.biPlanes = 1;
        bitmap_info.bmiHeader.biBitCount = 32;
        bitmap_info.bmiHeader.biCompression = BI_RGB;

        let mut bits = null_mut();

        let bitmap = CreateDIBSection(
            memory_dc,
            &bitmap_info,
            DIB_RGB_COLORS,
            &mut bits,
            null_mut(),
            0,
        );

        if bitmap.is_null() || bits.is_null() {
            let _ = DeleteDC(memory_dc);
            let _ = DestroyIcon(hicon);
            return Err("Could not create icon bitmap".to_string());
        }

        let old_object = SelectObject(memory_dc, bitmap);

        let drawn = DrawIconEx(
            memory_dc,
            0,
            0,
            hicon,
            ICON_SIZE,
            ICON_SIZE,
            0,
            null_mut(),
            DI_NORMAL,
        );

        if drawn == 0 {
            let _ = SelectObject(memory_dc, old_object);
            let _ = DeleteObject(bitmap);
            let _ = DeleteDC(memory_dc);
            let _ = DestroyIcon(hicon);
            return Err("Could not draw icon".to_string());
        }

        let byte_len = (ICON_SIZE * ICON_SIZE * 4) as usize;
        let bgra = std::slice::from_raw_parts(bits as *const u8, byte_len);

        let mut rgba = Vec::with_capacity(byte_len);
        let mut has_alpha = false;

        for pixel in bgra.chunks_exact(4) {
            let b = pixel[0];
            let g = pixel[1];
            let r = pixel[2];
            let a = pixel[3];

            if a > 0 {
                has_alpha = true;
            }

            rgba.push(r);
            rgba.push(g);
            rgba.push(b);
            rgba.push(a);
        }

        // Older icons sometimes draw with RGB but no alpha channel.
        // If that happens, keep non-black pixels visible.
        if !has_alpha {
            for pixel in rgba.chunks_exact_mut(4) {
                let r = pixel[0];
                let g = pixel[1];
                let b = pixel[2];

                if r != 0 || g != 0 || b != 0 {
                    pixel[3] = 255;
                }
            }
        }

        let _ = SelectObject(memory_dc, old_object);

        let _ = DeleteObject(bitmap);
        let _ = DeleteDC(memory_dc);
        let _ = DestroyIcon(hicon);

        let image = RgbaImage::from_raw(ICON_SIZE as u32, ICON_SIZE as u32, rgba)
            .ok_or_else(|| "Could not create PNG image from icon pixels".to_string())?;

        let mut cursor = Cursor::new(Vec::new());

        DynamicImage::ImageRgba8(image)
            .write_to(&mut cursor, ImageFormat::Png)
            .map_err(|error| format!("Could not encode icon PNG: {error}"))?;

        Ok(cursor.into_inner())
    }
}

const MAX_ICON_BYTES: u64 = 8 * 1024 * 1024; // picked files bigger than this are rejected, not resized
const ICON_PX: u32 = 64; // matches the dock tile; keeps settings.json small

fn encode_png_data_url(image: image::DynamicImage) -> Result<String, String> {
    use base64::{engine::general_purpose, Engine as _};
    use image::ImageFormat;
    use std::io::Cursor;

    // Always downscale and re-encode: a 12 MP photo would otherwise sit in settings.json as base64
    let thumb = image.thumbnail(ICON_PX, ICON_PX);

    let mut cursor = Cursor::new(Vec::new());
    thumb
        .write_to(&mut cursor, ImageFormat::Png)
        .map_err(|error| format!("Could not encode icon PNG: {error}"))?;

    Ok(format!(
        "data:image/png;base64,{}",
        general_purpose::STANDARD.encode(cursor.into_inner())
    ))
}

#[tauri::command]
pub async fn read_file_data_url(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || read_file_blocking(path))
        .await
        .map_err(|error| format!("Read task failed: {error}"))?
}

fn read_file_blocking(path: String) -> Result<String, String> {
    let ext = path
        .rsplit('.')
        .next()
        .map(|e| e.to_lowercase())
        .unwrap_or_default();

    if !matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "ico" | "bmp"
    ) {
        return Err(format!("Unsupported icon file type: .{ext}"));
    }

    let size = std::fs::metadata(&path)
        .map_err(|error| error.to_string())?
        .len();

    if size > MAX_ICON_BYTES {
        return Err(format!(
            "Image is {} MB; pick one under {} MB",
            size / 1_048_576,
            MAX_ICON_BYTES / 1_048_576
        ));
    }

    let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
    let image = image::load_from_memory(&bytes)
        .map_err(|error| format!("Could not decode image: {error}"))?;
    encode_png_data_url(image)
}

/// Domain only, never a full URL: the URL is built here so the webview cannot point this at an internal host.
fn is_safe_domain(domain: &str) -> bool {
    !domain.is_empty()
        && domain.len() <= 253
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && domain.contains('.')
        && domain
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
}

#[tauri::command]
pub async fn fetch_favicon_data_url(domain: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || fetch_favicon_blocking(domain))
        .await
        .map_err(|error| format!("Fetch task failed: {error}"))?
}

fn fetch_favicon_blocking(domain: String) -> Result<String, String> {
    use std::{io::Read, time::Duration};

    if !is_safe_domain(&domain) {
        return Err(format!("Refusing to fetch favicon for \"{domain}\""));
    }

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(6)))
        .build()
        .into();

    let candidates = [
        format!("https://www.google.com/s2/favicons?domain={domain}&sz=64"),
        format!("https://icons.duckduckgo.com/ip3/{domain}.ico"),
        format!("https://{domain}/favicon.ico"),
    ];

    let mut last_error = String::from("No favicon source succeeded");

    for url in candidates {
        let Ok(response) = agent.get(url.as_str()).call().map_err(|e| {
            last_error = e.to_string();
        }) else {
            continue;
        };

        let mut bytes = Vec::new();
        if response
            .into_body()
            .into_reader()
            .take(512 * 1024) // favicons are tiny
            .read_to_end(&mut bytes)
            .is_err()
        {
            continue;
        }

        if let Ok(image) = image::load_from_memory(&bytes) {
            if let Ok(data_url) = encode_png_data_url(image) {
                return Ok(data_url);
            }
        }
    }

    Err(last_error)
}

#[cfg(test)]
mod tests {
    use super::is_safe_domain;

    #[test]
    fn rejects_anything_that_is_not_a_plain_domain() {
        assert!(is_safe_domain("youtube.com"));
        assert!(is_safe_domain("music.youtube.com"));

        assert!(!is_safe_domain("localhost"));
        assert!(!is_safe_domain("127.0.0.1:8080"));
        assert!(!is_safe_domain("evil.com/../admin"));
        assert!(!is_safe_domain("evil.com&domain=internal"));
        assert!(!is_safe_domain("169.254.169.254/latest"));
        assert!(!is_safe_domain(""));
    }
}
