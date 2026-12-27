//! Portable settings, library and window placement in one INI file.
//! Legacy v2.2 `data={...}` is read and migrated without deleting applications.
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
};

const GROUPS: &[(&str, &[&str])] = &[
    ("Launcher", &["profile", "theme", "lastLibraryCategory", "lastGameCategory", "lastWebsiteCategory"]),
    (
        "Appearance",
        &[
            "fontFamily",
            "fontSize",
            "labelEffect",
            "labelEffectIntensity",
            "labelAutoScale",
            "labelStyle",
            "animation",
            "hoverScale",
            "shadow",
            "borderWidth",
            "buttonRadius",
        ],
    ),
    (
        "Layout",
        &[
            "libraryView",
            "gamesView",
            "websitesView",
            "cardStylePreset",
            "size",
            "width",
            "gap",
            "radius",
            "cardHeight",
            "cardPadding",
            "nameTop",
            "tileAlign",
            "categorySize",
            "categoryRadius",
            "categoryAlign",
            "contentPadding",
        ],
    ),
    (
        "Visibility",
        &[
            "showCategoryIcons",
            "showUpdate",
            "websiteShortcutStyle",
            "showFooter",
            "showHeading",
            "showLogo",
            "showNames",
            "showSearch",
            "showEdit",
        ],
    ),
    (
        "Games",
        &["gameCoverWidth", "gameCoverRatio", "showGameTitles"],
    ),
    (
        "Behavior",
        &[
            "launchMode",
            "sort",
            "favoritesOnly",
            "minimizeToTray",
            "closeToTray",
            "startMinimized",
        ],
    ),
];
const COLOR_KEYS: [&str; 8] = [
    "background",
    "bar",
    "foreground",
    "card",
    "accent",
    "border",
    "hover",
    "input",
];

fn interpret(s: &str) -> Value {
    // JSON primitives and strings allow accents, spaces, and delimiters safely.
    serde_json::from_str::<Value>(s)
        .unwrap_or_else(|_| Value::String(s.trim_matches('"').to_owned()))
}
fn legacy_data(content: &str) -> Option<&str> {
    let mut section = "";
    for line in content
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
    {
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|text| text.strip_suffix(']'))
        {
            section = name;
        } else if section.is_empty() || section.eq_ignore_ascii_case("ghost_launcher") {
            if let Some(value) = line.strip_prefix("data=") {
                return Some(value);
            }
        }
    }
    None
}

fn read_settings(content: &str, legacy: bool) -> Result<Value, String> {
    let content = content.trim_start_matches('\u{feff}');
    if legacy {
        if let Some(old) = legacy_data(content) {
            return parse_object(old, "legacy INI data");
        }
    }
    let mut result = serde_json::Map::new();
    let mut colors = BTreeMap::<String, String>::new();
    let mut section = String::new();
    for (number, line) in content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_owned();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("INI line {}: expected key=value", number + 1));
        };
        let key = key.trim();
        if section == "Colors" {
            colors.insert(
                key.into(),
                interpret(value.trim()).as_str().unwrap_or("").to_owned(),
            );
        } else if GROUPS
            .iter()
            .any(|(name, keys)| *name == section && keys.contains(&key))
        {
            result.insert(key.into(), interpret(value.trim()));
        }
    }
    if !colors.is_empty() {
        let defaults = [
            "#191919", "#242424", "#eeeeee", "#303030", "#777777", "#484848", "#414141", "#202020",
        ];
        let vals = COLOR_KEYS
            .iter()
            .enumerate()
            .map(|(i, k)| Value::String(colors.get(*k).cloned().unwrap_or(defaults[i].into())))
            .collect();
        result.insert("colors".into(), Value::Array(vals));
    }
    Ok(Value::Object(result))
}
fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let (tmp, mut file) = loop {
        let mut name = path
            .file_name()
            .ok_or("Invalid configuration path")?
            .to_os_string();
        name.push(format!(
            ".{}.{}.tmp",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let tmp = path.with_file_name(name);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
        {
            Ok(file) => break (tmp, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    };
    let result = file
        .write_all(content.as_bytes())
        .and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result.map_err(|e| e.to_string())
}
fn quoted(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".into())
}
fn render_settings(data: &Value) -> String {
    let mut s=String::from("; ghost_launcher - portable configuration. Close the launcher before editing.\n; Keep JSON data values on a single line.\n\n");
    for (section, keys) in GROUPS {
        s.push_str(&format!("[{}]\n", section));
        for key in *keys {
            if let Some(value) = data.get(*key) {
                s.push_str(&format!("{}={}\n", key, quoted(value)));
            }
        }
        s.push('\n');
    }
    s.push_str("[Colors]\n");
    if let Some(c) = data.get("colors").and_then(Value::as_array) {
        for (i, key) in COLOR_KEYS.iter().enumerate() {
            if let Some(value) = c.get(i) {
                s.push_str(&format!("{}={}\n", key, quoted(value)));
            }
        }
    }
    s
}

const CONFIG_FILE: &str = "ghost_launcher.ini";
const LIBRARY_KEYS: &[&str] = &[
    "profiles",
    "categories",
    "gameCategories",
    "websites",
    "websiteCategories",
    "allBackgrounds",
];
static CONFIG_LOCK: Mutex<()> = Mutex::new(());
type Object = serde_json::Map<String, Value>;

#[derive(Default)]
struct Document {
    settings: Object,
    library: Object,
    window: Option<Object>,
    salamander: Option<Object>,
    original_ini: String,
}

fn parse_object(text: &str, source: &str) -> Result<Value, String> {
    let data: Value = serde_json::from_str(text).map_err(|e| format!("{source}: {e}"))?;
    if data.is_object() {
        Ok(data)
    } else {
        Err(format!("{source}: expected a JSON object"))
    }
}

fn read_optional(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn data_section(section: &str) -> bool {
    matches!(section, "Library" | "Window" | "Extra Settings" | "Open Salamander")
}

fn managed_setting(key: &str) -> bool {
    key == "colors" || GROUPS.iter().any(|(_, keys)| keys.contains(&key))
}

impl Document {
    fn parse(content: String) -> Result<Self, String> {
        let mut document = Self {
            settings: read_settings(&content, false)?.as_object().unwrap().clone(),
            ..Self::default()
        };
        let mut section = "";
        let mut seen = std::collections::BTreeSet::new();
        for line in content
            .trim_start_matches('\u{feff}')
            .lines()
            .map(str::trim)
        {
            if let Some(name) = line
                .strip_prefix('[')
                .and_then(|text| text.strip_suffix(']'))
            {
                section = name;
            } else if data_section(section) {
                let Some((key, value)) = line.split_once('=') else {
                    continue;
                };
                if key.trim() != "data" || line.starts_with([';', '#']) {
                    continue;
                }
                if !seen.insert(section) {
                    return Err(format!("{CONFIG_FILE}: repeated [{section}] data"));
                }
                let object = parse_object(value.trim(), section)?
                    .as_object()
                    .unwrap()
                    .clone();
                match section {
                    "Library" => document.library = object,
                    "Window" => document.window = Some(object),
                    "Open Salamander" => document.salamander = Some(object),
                    "Extra Settings" => {
                        document
                            .settings
                            .extend(object.into_iter().filter(|(key, _)| {
                                !managed_setting(key) && !LIBRARY_KEYS.contains(&key.as_str())
                            }))
                    }
                    _ => unreachable!(),
                }
            }
        }
        document.original_ini = content;
        Ok(document)
    }

    fn write(&self, path: &Path) -> Result<(), String> {
        let mut output = render_settings(&Value::Object(self.settings.clone()));
        output.push_str(&format!(
            "\n[Library]\ndata={}\n",
            quoted(&Value::Object(self.library.clone()))
        ));
        if let Some(window) = &self.window {
            output.push_str(&format!(
                "\n[Window]\ndata={}\n",
                quoted(&Value::Object(window.clone()))
            ));
        }
        if let Some(settings) = &self.salamander {
            output.push_str(&format!("\n[Open Salamander]\ndata={}\n", quoted(&Value::Object(settings.clone()))));
        }
        let extra: Object = self
            .settings
            .iter()
            .filter(|(key, _)| !managed_setting(key))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        if !extra.is_empty() {
            output.push_str(&format!(
                "\n[Extra Settings]\ndata={}\n",
                quoted(&Value::Object(extra))
            ));
        }
        let mut section = "";
        let mut written = None;
        for line in self.original_ini.trim_start_matches('\u{feff}').lines() {
            let trimmed = line.trim();
            if let Some(name) = trimmed
                .strip_prefix('[')
                .and_then(|text| text.strip_suffix(']'))
            {
                section = name;
                continue;
            }
            if trimmed.starts_with([';', '#']) {
                continue;
            }
            let Some((key, _)) = trimmed.split_once('=') else {
                continue;
            };
            let key = key.trim();
            if GROUPS
                .iter()
                .any(|(name, keys)| *name == section && keys.contains(&key))
                || (section == "Colors" && COLOR_KEYS.contains(&key))
                || (data_section(section) && key == "data")
            {
                continue;
            }
            if written != Some(section) {
                output.push_str(&format!("\n[{section}]\n"));
                written = Some(section);
            }
            output.push_str(line);
            output.push('\n');
        }
        write_atomic(path, &output)
    }
}

fn read_or_migrate(base: &Path) -> Result<Document, String> {
    let path = base.join(CONFIG_FILE);
    if let Some(content) = read_optional(&path)? {
        return Document::parse(content);
    }
    let settings = read_optional(&base.join("config.ini"))?;
    let library = read_optional(&base.join("library.json"))?;
    let window = read_optional(&base.join("window-state.json"))?;
    if settings.is_none() && library.is_none() && window.is_none() {
        return Ok(Document::default());
    }

    let mut document = Document::default();
    if let Some(raw) = &settings {
        document.settings = read_settings(raw, true)?.as_object().unwrap().clone();
        for key in LIBRARY_KEYS {
            if let Some(value) = document.settings.remove(*key) {
                document.library.insert((*key).to_owned(), value);
            }
        }
        document.original_ini = if let Some(data) = legacy_data(raw) {
            raw.replacen(&format!("data={data}"), "; Legacy settings imported", 1)
        } else {
            raw.clone()
        };
    }
    if let Some(raw) = &library {
        document.library.extend(
            parse_object(raw, "library.json")?
                .as_object()
                .unwrap()
                .clone(),
        );
    }
    if let Some(raw) = &window {
        // Earlier versions also centered the window when its placement was unreadable.
        document.window = parse_object(raw, "window-state.json")
            .ok()
            .and_then(|value| value.as_object().cloned());
    }
    let backups = base.join(".backup").join("legacy-config");
    fs::create_dir_all(&backups).map_err(|e| e.to_string())?;
    for (name, content) in [
        ("config.ini", settings),
        ("library.json", library),
        ("window-state.json", window),
    ] {
        let Some(content) = content else { continue };
        for index in 0.. {
            let backup = backups.join(if index == 0 {
                name.to_owned()
            } else {
                format!("{name}.{index}")
            });
            match read_optional(&backup)? {
                Some(existing) if existing == content => break,
                Some(_) => continue,
                None => {
                    write_atomic(&backup, &content)?;
                    break;
                }
            }
        }
    }
    document.write(&path)?;
    Ok(document)
}

pub(crate) fn load(base: PathBuf) -> Result<Value, String> {
    let _guard = CONFIG_LOCK.lock().map_err(|e| e.to_string())?;
    let mut document = read_or_migrate(&base)?;
    let path = base.join(CONFIG_FILE);
    if !path.exists() {
        document.write(&path)?;
    }
    for key in LIBRARY_KEYS {
        if let Some(value) = document.library.remove(*key) {
            document.settings.insert((*key).to_owned(), value);
        }
    }
    document
        .settings
        .entry("profiles")
        .or_insert_with(|| json!({"Default":[]}));
    let mut data = Value::Object(document.settings);
    crate::portable_paths::normalise_profiles(&base, &mut data);
    Ok(data)
}

pub(crate) fn save(base: PathBuf, mut data: Value) -> Result<(), String> {
    if !data.is_object() {
        return Err("Invalid configuration".into());
    }
    crate::portable_paths::normalise_profiles(&base, &mut data);
    let _guard = CONFIG_LOCK.lock().map_err(|e| e.to_string())?;
    let mut document = read_or_migrate(&base)?;
    for (key, value) in data.as_object().unwrap() {
        if LIBRARY_KEYS.contains(&key.as_str()) {
            document.library.insert(key.clone(), value.clone());
        } else if managed_setting(key) {
            document.settings.insert(key.clone(), value.clone());
        }
    }
    document.write(&base.join(CONFIG_FILE))
}

pub(crate) fn behavior_flag(base: PathBuf, key: &str) -> bool {
    let Ok(_guard) = CONFIG_LOCK.lock() else {
        return false;
    };
    read_or_migrate(&base)
        .ok()
        .and_then(|document| document.settings.get(key).and_then(Value::as_bool))
        .unwrap_or(false)
}

pub(crate) fn load_window(base: &Path) -> Result<Option<Value>, String> {
    let _guard = CONFIG_LOCK.lock().map_err(|e| e.to_string())?;
    Ok(read_or_migrate(base)?.window.map(Value::Object))
}

pub(crate) fn save_window(base: &Path, window: Object) -> Result<(), String> {
    let _guard = CONFIG_LOCK.lock().map_err(|e| e.to_string())?;
    let mut document = read_or_migrate(base)?;
    document
        .window
        .get_or_insert_with(Object::new)
        .extend(window);
    document.write(&base.join(CONFIG_FILE))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upgrades_and_preserves_library_and_backgrounds() {
        let base = std::env::temp_dir().join(format!("ghost-config-test-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        let legacy = [
            (
                "config.ini",
                "[Launcher]\nprofile=\"Default\"\n[Custom]\nkeep=123\ndata=custom\n",
            ),
            (
                "library.json",
                r#"{"profiles":{"Default":[{"name":"Demo","path":".\\Apps\\app.exe"}]},"custom":{"keep":true}}"#,
            ),
            (
                "window-state.json",
                r#"{"x":50,"y":60,"width":1000,"height":720,"maximized":true,"custom":17}"#,
            ),
        ];
        for (name, value) in legacy {
            fs::write(base.join(name), value).unwrap();
        }
        let mut data = load(base.clone()).unwrap();
        assert_eq!(load_window(&base).unwrap().unwrap()["width"], 1000);
        assert_eq!(data["profiles"]["Default"][0]["path"], ".\\Apps\\app.exe");
        data["categories"] = json!([{"name":"General","background":{"image":"photo.png","opacity":50,"mode":"Fill"}}]);
        data["allBackgrounds"] = json!({"Games":{"color":"#000000","opacity":100}});
        data["profiles"]["Default"][0]["backgroundColor"] = json!({"color":"#123456","opacity":75});
        data["closeToTray"] = json!(true);
        data["websites"] = json!([{"url":"https://example.com","name":"Example","category":"General","backgroundColor":{"color":"#172334","opacity":40}}]);
        data["websiteCategories"] = json!([{"name":"General","color":"#4388cc","icon":"🌐"}]);
        data["cardStylePreset"] = json!("Neon");
        data["labelAutoScale"] = json!(false);
        data["labelStyle"] = json!("Line above");
        data["websiteShortcutStyle"] = json!("Transparent");
        data["lastLibraryCategory"] = json!("General");
        data["lastGameCategory"] = json!("Action");
        data["lastWebsiteCategory"] = json!("News");
        // Independent saves must preserve the other part of the shared INI.
        std::thread::scope(|scope| {
            scope.spawn(|| save(base.clone(), data).unwrap());
            scope.spawn(|| {
                save_window(
                    &base,
                    json!({"x":180,"maximized":false})
                        .as_object()
                        .unwrap()
                        .clone(),
                )
                .unwrap()
            });
        });
        let loaded = load(base.clone()).unwrap();
        assert_eq!(
            loaded["profiles"]["Default"][0]["backgroundColor"]["color"],
            "#123456"
        );
        assert_eq!(loaded["categories"][0]["background"]["opacity"], 50);
        assert_eq!(loaded["allBackgrounds"]["Games"]["color"], "#000000");
        assert!(behavior_flag(base.clone(), "closeToTray"));
        assert_eq!(loaded["websites"][0]["url"], "https://example.com");
        assert_eq!(loaded["websiteCategories"][0]["icon"], "🌐");
        assert_eq!(loaded["cardStylePreset"], "Neon");
        assert_eq!(loaded["labelAutoScale"], false);
        assert_eq!(loaded["labelStyle"], "Line above");
        assert_eq!(loaded["websiteShortcutStyle"], "Transparent");
        assert_eq!(loaded["lastLibraryCategory"], "General");
        assert_eq!(loaded["lastGameCategory"], "Action");
        assert_eq!(loaded["lastWebsiteCategory"], "News");
        for (name, value) in legacy {
            assert_eq!(fs::read_to_string(base.join(name)).unwrap(), value);
            assert_eq!(
                fs::read_to_string(base.join(".backup").join("legacy-config").join(name)).unwrap(),
                value
            );
        }
        let combined = fs::read_to_string(base.join(CONFIG_FILE)).unwrap();
        assert!(combined.contains("keep=123") && combined.contains("data=custom"));
        let parsed = Document::parse(combined).unwrap();
        assert_eq!(parsed.library["custom"]["keep"], true);
        let placement = load_window(&base).unwrap().unwrap();
        assert_eq!(placement["x"], 180);
        assert_eq!(placement["custom"], 17);
        assert_eq!(placement["maximized"], false);
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn refuses_to_overwrite_an_unreadable_combined_file() {
        let base =
            std::env::temp_dir().join(format!("ghost-config-invalid-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        let invalid = "[Library]\ndata={incomplete\n";
        fs::write(base.join(CONFIG_FILE), invalid).unwrap();
        assert!(load(base.clone()).is_err());
        assert!(save(base.clone(), json!({"theme":"Light"})).is_err());
        assert!(save_window(&base, Object::new()).is_err());
        assert_eq!(fs::read_to_string(base.join(CONFIG_FILE)).unwrap(), invalid);
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn migrates_json_in_legacy_ini_with_unknown_settings() {
        let base = std::env::temp_dir().join(format!("ghost-config-json-{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        let legacy = "[ghost_launcher]\ndata={\"theme\":\"Ocean\",\"profiles\":{\"Default\":[{\"path\":\"app.exe\"}]},\"extra\":42}\n";
        fs::write(base.join("config.ini"), legacy).unwrap();
        let loaded = load(base.clone()).unwrap();
        let path = loaded["profiles"]["Default"][0]["path"].as_str().unwrap();
        assert_eq!(crate::portable_paths::resolve(&base, path), base.join("app.exe"));
        assert_eq!(loaded["theme"], "Ocean");
        save(base.clone(), json!({"theme":"Light"})).unwrap();
        let loaded = load(base.clone()).unwrap();
        assert_eq!(loaded["theme"], "Light");
        assert_eq!(loaded["extra"], 42);
        fs::remove_dir_all(base).unwrap();
    }
}
