use serde::Deserialize;
use serde_json::Value;
use std::{collections::HashSet, path::Path};

const PREFIX: &str = "shell:AppsFolder\\";

pub(crate) fn is_shell_path(path: &str) -> bool {
    path.get(..PREFIX.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(PREFIX))
}

pub(crate) fn package_id(path: &str) -> Option<&str> {
    if !is_shell_path(path) {
        return None;
    }
    let id = &path[PREFIX.len()..];
    let (family, app) = id.split_once('!')?;
    let valid = |part: &str| {
        !part.is_empty()
            && part.as_bytes()[0].is_ascii_alphanumeric()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    };
    (id.len() <= 128 && family.contains('_') && valid(family) && valid(app)).then_some(id)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StartApps {
    shortcuts: Vec<String>,
    packages: Vec<PackagedApp>,
}

#[derive(Deserialize)]
struct PackagedApp {
    name: String,
    id: String,
}

#[tauri::command]
pub(crate) async fn scan_windows_apps() -> Result<Vec<Value>, String> {
    tauri::async_runtime::spawn_blocking(scan)
        .await
        .map_err(|e| e.to_string())?
}

fn scan() -> Result<Vec<Value>, String> {
    let output = super::hidden("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("installed_apps.ps1"),
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "Windows app scan failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let entries: StartApps = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Windows app scan returned invalid data: {e}"))?;
    let mut rows = super::prepare_dropped(
        entries
            .shortcuts
            .into_iter()
            .filter(|path| {
                Path::new(path)
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("lnk"))
            })
            .collect(),
    );
    let mut seen = HashSet::new();
    for item in entries.packages {
        let path = format!("{PREFIX}{}", item.id);
        let name = item.name.trim();
        if package_id(&path).is_some() && !name.is_empty() && seen.insert(path.to_ascii_lowercase())
        {
            rows.push(super::application_entry(name, &path));
        }
    }
    rows.sort_by_cached_key(|row| row["name"].as_str().unwrap_or_default().to_lowercase());
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_packaged_app_ids_and_rejects_other_shell_targets() {
        assert_eq!(
            package_id(r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            Some("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App")
        );
        for invalid in [
            r"shell:AppsFolder\..\something",
            r"shell:AppsFolder\Other_App!App & calc.exe",
            r"shell:AppsFolder\Other_App!App!Second",
            r"shell:Downloads\Other_App!App",
            r"C:\app.exe",
        ] {
            assert_eq!(package_id(invalid), None);
        }
    }
}
