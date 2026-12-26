//! Reads the launcher extensions in the user's folder. Their scripts are only read here;
//! the launcher page runs them in a sandbox. The format is in docs/EXTENSIONS.md.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

const FORMAT: u32 = 1;
const MAX_EXTENSIONS: usize = 50;
const MAX_MANIFEST_BYTES: u64 = 16 * 1024;
const MAX_SCRIPT_BYTES: u64 = 256 * 1024;

#[derive(Debug, Deserialize)]
struct Manifest {
    format: u32,
    name: String,
    #[serde(default)]
    description: String,
    keyword: String,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Extension {
    /// The name of its folder.
    id: String,
    name: String,
    description: String,
    keyword: String,
    script: String,
    /// Why it can't be used.
    problem: Option<String>,
}

fn extensions_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join("extensions"))
        .map_err(|error| format!("Could not find the extensions folder: {error}"))
}

fn read_text(folder: &Path, name: &str, max_bytes: u64) -> Result<String, String> {
    let mut bytes = Vec::new();
    fs::File::open(folder.join(name))
        .and_then(|file| file.take(max_bytes + 1).read_to_end(&mut bytes))
        .map_err(|_| format!("Can't read {name}"))?;
    if bytes.len() as u64 > max_bytes {
        return Err(format!("{name} is larger than {} KB", max_bytes / 1024));
    }
    let text = String::from_utf8(bytes).map_err(|_| format!("{name} is not UTF-8 text"))?;
    // Notepad can put this mark at the start.
    Ok(text.trim_start_matches('\u{feff}').to_string())
}

fn read_extension(folder: &Path) -> Result<Extension, String> {
    let manifest = read_text(folder, "manifest.json", MAX_MANIFEST_BYTES)?;
    let manifest: Manifest = serde_json::from_str(&manifest)
        .map_err(|error| format!("manifest.json has a mistake: {error}"))?;
    if manifest.format != FORMAT {
        return Err(format!("This version of Dock Studio needs \"format\": {FORMAT}"));
    }
    if manifest.name.trim().is_empty() {
        return Err("manifest.json needs a name".to_string());
    }
    let keyword = manifest.keyword;
    if keyword.is_empty() || keyword.starts_with('=') || keyword.contains(char::is_whitespace) {
        return Err("The keyword must be one word that doesn't start with =".to_string());
    }
    Ok(Extension {
        name: manifest.name.trim().to_string(),
        description: manifest.description.trim().to_string(),
        keyword,
        script: read_text(folder, "main.js", MAX_SCRIPT_BYTES)?,
        ..Extension::default()
    })
}

fn read_all(dir: &Path) -> Vec<Extension> {
    let Ok(children) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> =
        children.flatten().map(|child| child.path()).filter(|path| path.is_dir()).collect();
    folders.sort();
    folders
        .into_iter()
        .take(MAX_EXTENSIONS)
        .filter_map(|folder| {
            let id = folder.file_name()?.to_string_lossy().into_owned();
            let extension = read_extension(&folder).unwrap_or_else(|problem| Extension {
                name: id.clone(),
                problem: Some(problem),
                ..Extension::default()
            });
            Some(Extension { id, ..extension })
        })
        .collect()
}

#[tauri::command(async)]
pub fn list_extensions(app: AppHandle) -> Result<Vec<Extension>, String> {
    Ok(read_all(&extensions_dir(&app)?))
}

#[tauri::command]
pub fn open_extensions_folder(app: AppHandle) -> Result<(), String> {
    let dir = extensions_dir(&app)?;
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Could not create the extensions folder: {error}"))?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|error| format!("Could not open the extensions folder: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_good_extensions_and_explains_bad_ones() {
        let dir = std::env::temp_dir().join(format!("dock-extensions-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert!(read_all(&dir).is_empty());
        let add = |id: &str, manifest: &str, script: Option<&str>| {
            let folder = dir.join(id);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("manifest.json"), manifest).unwrap();
            if let Some(script) = script {
                fs::write(folder.join("main.js"), script).unwrap();
            }
        };
        let good = r#"{"format":1,"name":" Dice ","keyword":"dice"}"#;
        add("a-good", &format!("\u{feff}{good}"), Some("search"));
        add("b-json", "{", Some(""));
        add("c-format", &good.replace(":1", ":2"), Some(""));
        add("d-keyword", &good.replace("\"dice\"", "\"two words\""), Some(""));
        add("e-no-script", good, None);
        add("f-big", good, Some(&"x".repeat(MAX_SCRIPT_BYTES as usize + 1)));
        fs::write(dir.join("a file"), "").unwrap();

        let all = read_all(&dir);
        let good = Extension {
            id: "a-good".into(),
            name: "Dice".into(),
            keyword: "dice".into(),
            script: "search".into(),
            ..Extension::default()
        };
        assert_eq!(all[0], good);
        let problems: Vec<&str> =
            all[1..].iter().map(|extension| extension.problem.as_deref().unwrap()).collect();
        assert_eq!(problems.len(), 5);
        for (problem, expected) in
            problems.iter().zip(["mistake", "\"format\": 1", "one word", "main.js", "256 KB"])
        {
            assert!(problem.contains(expected), "{problem}");
        }
        assert_eq!(all[1].name, "b-json");
        let _ = fs::remove_dir_all(dir);
    }
}
