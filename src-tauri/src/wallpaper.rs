use std::collections::HashMap;
use std::path::PathBuf;

const MAX_WALLPAPER_BYTES: u64 = 64 * 1024 * 1024;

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

#[cfg(test)]
mod tests {
    use super::extract_accent_from_image_bytes;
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
}
