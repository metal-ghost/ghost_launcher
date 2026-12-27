//! Relative paths are always relative to the directory containing ghost_launcher.exe
//! (or to the project root while running `tauri dev`).
use std::path::{Component, Path, PathBuf};

pub(crate) fn resolve(base: &Path, value: &str) -> PathBuf {
    let input = Path::new(value.trim());
    if input.is_absolute() { input.to_path_buf() } else { base.join(input) }
}

/// Canonicalise existing files to avoid false prefix matches (e.g. C:\\Ghost vs C:\\Ghost2)
/// and symlink-based mismatches. Missing paths are kept absolute unless the caller supplied
/// a relative path, so the file is allowed to be reinstalled in place later.
pub(crate) fn store(base: &Path, value: &str) -> String {
    if value.trim().is_empty() { return String::new(); }
    if crate::installed_apps::is_shell_path(value.trim()) { return value.trim().to_owned(); }
    let full = resolve(base, value);
    if let (Ok(base_resolved), Ok(file_resolved)) = (base.canonicalize(), full.canonicalize()) {
        if let Ok(relative) = file_resolved.strip_prefix(&base_resolved) {
            return relative_to_string(relative);
        }
    }
    // Lexical fallback is useful for paths to files that have not yet been created.
    if !full.exists() {
      if let Ok(relative) = full.strip_prefix(base) {
        if !relative.components().any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_))) {
            return relative_to_string(relative);
        }
      }
    }
    // Preserve external absolute paths and hand-entered relative paths.
    value.trim().to_owned()
}

fn relative_to_string(relative: &Path) -> String {
    let text = relative.to_string_lossy();
    if text.is_empty() { ".".to_owned() } else { format!(".{}{}", std::path::MAIN_SEPARATOR, text) }
}

pub(crate) fn normalise_profiles(base: &Path, data: &mut serde_json::Value) {
    for group in ["categories","gameCategories"] {
        if let Some(items)=data.get_mut(group).and_then(|v|v.as_array_mut()){for item in items {if let Some(bg)=item.get_mut("background"){normalise_background(base,bg);}}}
    }
    if let Some(items)=data.get_mut("allBackgrounds").and_then(|v|v.as_object_mut()){for bg in items.values_mut(){normalise_background(base,bg);}}
    if let Some(profiles) = data.get_mut("profiles").and_then(|v| v.as_object_mut()) {
        for entries in profiles.values_mut() {
            if let Some(entries) = entries.as_array_mut() {
                for entry in entries {
                    for key in ["path", "icon", "cover"] {
                        if let Some(s) = entry.get(key).and_then(|v| v.as_str()) {
                            let new_value = store(base, s);
                            if let Some(obj) = entry.as_object_mut() {
                                obj.insert(key.to_owned(), serde_json::Value::String(new_value));
                            }
                        }
                    }
                }
            }
        }
    }
}

fn normalise_background(base:&Path,bg:&mut serde_json::Value){
 if let Some(path)=bg.get("image").and_then(|v|v.as_str()){let path=store(base,path);bg["image"]=serde_json::Value::String(path);}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn makes_relative_and_resolves() {
        let base = std::env::temp_dir().join("ghost_launcher_portable_test");
        let child = base.join("Apps").join("tool.exe");
        let relative = store(&base, child.to_str().unwrap());
        assert_eq!(relative, format!(".{}Apps{}tool.exe", std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR));
        assert_eq!(resolve(&base, &relative), child);
    }
    #[test]
    fn preserves_external_and_empty_paths() {
        let base = std::env::temp_dir().join("ghost_launcher_portable_test");
        assert_eq!(store(&base, ""), "");
        assert_eq!(store(&base, "..\\other.exe"), "..\\other.exe");
    }
}
