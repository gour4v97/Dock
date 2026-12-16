use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tauri::Manager;

const MAX_WALLPAPER_BYTES: u64 = 64 * 1024 * 1024;
const MAX_REMOTE_WALLPAPER_BYTES: usize = 32 * 1024 * 1024;

#[cfg(target_os = "windows")]
fn get_desktop_wallpaper_path() -> Result<PathBuf, String> {
    use std::ffi::{c_void, OsString};
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETDESKWALLPAPER};

    let mut buf = [0u16; 1024];
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            buf.as_mut_ptr() as *mut c_void,
            0,
        )
    };

    if ok != 0 {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        if len > 0 {
            let candidate = PathBuf::from(OsString::from_wide(&buf[..len]));
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }

    if let Ok(appdata) = std::env::var("APPDATA") {
        let transcoded = PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Themes")
            .join("TranscodedWallpaper");
        if transcoded.is_file() {
            return Ok(transcoded);
        }
    }

    Err("No image wallpaper is currently set".to_string())
}

#[cfg(not(target_os = "windows"))]
fn get_desktop_wallpaper_path() -> Result<PathBuf, String> {
    Err("Wallpaper sampling is only supported on Windows".to_string())
}

pub fn extract_accent_from_image_bytes(bytes: &[u8]) -> Result<String, String> {
    let img = image::load_from_memory(bytes)
        .map_err(|error| format!("Could not decode wallpaper image: {error}"))?;
    let thumb = img.thumbnail(64, 64).to_rgba8();

    #[derive(Default)]
    struct Bucket {
        score: f64,
        r_sum: f64,
        g_sum: f64,
        b_sum: f64,
        weight_sum: f64,
    }

    let mut buckets: HashMap<u16, Bucket> = HashMap::new();

    for pixel in thumb.pixels() {
        let [r, g, b, a] = pixel.0;
        if a < 128 {
            continue;
        }

        let rf = r as f64 / 255.0;
        let gf = g as f64 / 255.0;
        let bf = b as f64 / 255.0;
        let max = rf.max(gf).max(bf);
        let min = rf.min(gf).min(bf);
        let sat = if max > 0.0 { (max - min) / max } else { 0.0 };
        let lum = 0.2126 * rf + 0.7152 * gf + 0.0722 * bf;

        // Favour saturated mid-tones over near-black shadows and blown-out whites.
        let extreme_penalty = if lum < 0.12 || lum > 0.92 { 0.12 } else { 1.0 };
        let weight = (0.15 + sat * 3.2) * extreme_penalty;

        let key = (((r >> 4) as u16) << 8) | (((g >> 4) as u16) << 4) | ((b >> 4) as u16);
        let entry = buckets.entry(key).or_default();
        entry.score += weight;
        entry.r_sum += r as f64 * weight;
        entry.g_sum += g as f64 * weight;
        entry.b_sum += b as f64 * weight;
        entry.weight_sum += weight;
    }

    let best = buckets
        .into_values()
        .max_by(|a, b| a.score.total_cmp(&b.score))
        .filter(|b| b.weight_sum > 0.0)
        .ok_or_else(|| "Wallpaper has no opaque pixels to sample".to_string())?;

    let mut r = best.r_sum / best.weight_sum;
    let mut g = best.g_sum / best.weight_sum;
    let mut b = best.b_sum / best.weight_sum;

    // Lift very dark sampled accents slightly so they stay legible on dark cards.
    let lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0;
    if lum > 0.01 && lum < 0.28 {
        let boost = (0.28 / lum).min(2.2);
        r = (r * boost).min(255.0);
        g = (g * boost).min(255.0);
        b = (b * boost).min(255.0);
    }

    Ok(format!(
        "#{:02x}{:02x}{:02x}",
        r.round().clamp(0.0, 255.0) as u8,
        g.round().clamp(0.0, 255.0) as u8,
        b.round().clamp(0.0, 255.0) as u8
    ))
}

fn sample_wallpaper_accent_blocking() -> Result<String, String> {
    let path = get_desktop_wallpaper_path()?;
    let size = std::fs::metadata(&path)
        .map_err(|error| format!("Could not read wallpaper metadata: {error}"))?
        .len();

    if size > MAX_WALLPAPER_BYTES {
        return Err("Wallpaper file is too large to sample".to_string());
    }

    let bytes = std::fs::read(&path)
        .map_err(|error| format!("Could not read wallpaper file: {error}"))?;
    extract_accent_from_image_bytes(&bytes)
}

#[tauri::command]
pub async fn sample_wallpaper_accent() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(sample_wallpaper_accent_blocking)
        .await
        .map_err(|error| format!("Wallpaper sampling task failed: {error}"))?
}

fn is_safe_remote_wallpaper_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    let Some(rest) = trimmed.strip_prefix("https://") else {
        return false;
    };
    let host_port = rest.split(['/', '?', '#']).next().unwrap_or("");
    if host_port.is_empty() || host_port.contains('@') {
        return false;
    }
    let host = host_port
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if host.is_empty()
        || !host.contains('.')
        || host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.starts_with("127.")
        || host.starts_with("10.")
        || host.starts_with("192.168.")
        || host.starts_with("169.254.")
        || host.starts_with("0.")
        || host.starts_with('[')
    {
        return false;
    }
    if let Some(second_octet) = host
        .strip_prefix("172.")
        .and_then(|s| s.split('.').next())
        .and_then(|n| n.parse::<u8>().ok())
    {
        if (16..=31).contains(&second_octet) {
            return false;
        }
    }
    true
}

#[cfg(target_os = "windows")]
fn apply_windows_wallpaper(path: &Path) -> Result<(), String> {
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
    };

    let wide: Vec<u16> = OsStr::new(path).encode_wide().chain(Some(0)).collect();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            wide.as_ptr() as *mut c_void,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok == 0 {
        return Err("Windows rejected the wallpaper update".to_string());
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn apply_windows_wallpaper(_path: &Path) -> Result<(), String> {
    Err("Setting desktop wallpaper is only supported on Windows".to_string())
}

fn save_and_apply_wallpaper_bytes(app: &tauri::AppHandle, bytes: &[u8]) -> Result<String, String> {
    use image::ImageFormat;

    let decoded = image::load_from_memory(bytes)
        .map_err(|error| format!("Could not decode wallpaper image: {error}"))?;

    let config_dir = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not locate app config directory: {error}"))?;
    let dock_dir = config_dir.join("dock");
    std::fs::create_dir_all(&dock_dir)
        .map_err(|error| format!("Could not prepare wallpaper folder: {error}"))?;

    let is_jpeg = bytes.starts_with(&[0xFF, 0xD8, 0xFF]);
    let is_png = bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);

    let target_path = if is_jpeg {
        let p = dock_dir.join("wallpaper.jpg");
        std::fs::write(&p, bytes).map_err(|e| format!("Could not save wallpaper: {e}"))?;
        p
    } else if is_png {
        let p = dock_dir.join("wallpaper.png");
        std::fs::write(&p, bytes).map_err(|e| format!("Could not save wallpaper: {e}"))?;
        p
    } else {
        let p = dock_dir.join("wallpaper.png");
        decoded
            .save_with_format(&p, ImageFormat::Png)
            .map_err(|e| format!("Could not encode wallpaper PNG: {e}"))?;
        p
    };

    apply_windows_wallpaper(&target_path)?;
    extract_accent_from_image_bytes(bytes)
}

#[tauri::command]
pub async fn set_desktop_wallpaper_from_file(
    app: tauri::AppHandle,
    path: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cleaned = path.trim().trim_matches('"');
        let size = std::fs::metadata(cleaned)
            .map_err(|error| format!("Could not read wallpaper file: {error}"))?
            .len();
        if size > MAX_WALLPAPER_BYTES {
            return Err("Wallpaper file is too large (max 64 MB)".to_string());
        }
        let bytes = std::fs::read(cleaned)
            .map_err(|error| format!("Could not read wallpaper file: {error}"))?;
        save_and_apply_wallpaper_bytes(&app, &bytes)
    })
    .await
    .map_err(|error| format!("Wallpaper task failed: {error}"))?
}

#[tauri::command]
pub async fn set_desktop_wallpaper_from_url(
    app: tauri::AppHandle,
    url: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use std::io::Read;
        use std::time::Duration;

        if !is_safe_remote_wallpaper_url(&url) {
            return Err("Only public https:// image URLs are allowed".to_string());
        }

        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
            .into();

        let response = agent
            .get(url.trim())
            .call()
            .map_err(|error| format!("Could not download wallpaper: {error}"))?;

        let mut bytes = Vec::new();
        response
            .into_body()
            .into_reader()
            .take((MAX_REMOTE_WALLPAPER_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("Failed reading wallpaper response: {error}"))?;

        if bytes.len() > MAX_REMOTE_WALLPAPER_BYTES {
            return Err("Remote wallpaper is larger than 32 MB".to_string());
        }

        save_and_apply_wallpaper_bytes(&app, &bytes)
    })
    .await
    .map_err(|error| format!("Wallpaper download task failed: {error}"))?
}

#[cfg(test)]
mod tests {
    use super::{extract_accent_from_image_bytes, is_safe_remote_wallpaper_url};
    use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
    use std::io::Cursor;

    #[test]
    fn picks_vibrant_accent_over_neutral_background() {
        let mut img = RgbaImage::from_pixel(16, 16, Rgba([18, 20, 24, 255]));
        for y in 4..12 {
            for x in 4..12 {
                img.put_pixel(x, y, Rgba([64, 140, 255, 255]));
            }
        }

        let mut cursor = Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(img)
            .write_to(&mut cursor, ImageFormat::Png)
            .unwrap();

        let accent = extract_accent_from_image_bytes(&cursor.into_inner()).unwrap();
        assert_eq!(accent, "#408cff");
    }

    #[test]
    fn validates_remote_wallpaper_urls() {
        assert!(is_safe_remote_wallpaper_url(
            "https://w.wallhaven.cc/full/ly/wallhaven-ly9qzq.jpg"
        ));
        assert!(!is_safe_remote_wallpaper_url("http://example.com/a.jpg"));
        assert!(!is_safe_remote_wallpaper_url("https://localhost/a.jpg"));
        assert!(!is_safe_remote_wallpaper_url("https://127.0.0.1/a.jpg"));
        assert!(!is_safe_remote_wallpaper_url("https://192.168.1.5/a.jpg"));
        assert!(!is_safe_remote_wallpaper_url("https://172.16.0.1/a.jpg"));
    }
}
