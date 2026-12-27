#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{path::{Path,PathBuf},fs,process::Command};
use serde_json::{Value,json};
mod window_state;
mod tray;
mod top_bar;
mod config;
mod websites;
mod windows_tools;
mod portable_paths;
mod installed_apps;
#[cfg(windows)] use std::os::windows::process::CommandExt;
fn base()->PathBuf {if cfg!(debug_assertions){std::env::current_dir().unwrap().parent().unwrap_or(Path::new(".")).to_path_buf()}else{std::env::current_exe().unwrap().parent().unwrap().to_path_buf()}}
fn hidden(program:&str)->Command {let mut c=Command::new(program); #[cfg(windows)] {c.creation_flags(0x08000000);} c}
#[tauri::command] fn load()->Result<Value,String>{config::load(base())}
#[tauri::command] fn save(data:Value)->Result<(),String>{config::save(base(),data)}
#[tauri::command] fn pick(kind:String)->Option<String>{let d=rfd::FileDialog::new(); let p=match kind.as_str(){"folder"=>d.pick_folder(),"icon"=>d.add_filter("Images",&["png","jpg","jpeg","ico","bmp"]).pick_file(),"cover"=>d.add_filter("Cover images",&["png","jpg","jpeg","webp","bmp"]).pick_file(),_=>d.add_filter("Applications",&["exe","lnk"]).pick_file()};p.map(|p|portable_paths::store(&base(), &p.to_string_lossy()))}
#[tauri::command] fn scan(folder:String,recursive:bool)->Vec<Value>{fn walk(p:&Path,r:bool,out:&mut Vec<Value>){if let Ok(rd)=fs::read_dir(p){for e in rd.flatten(){let p=e.path();if e.file_type().map(|t|t.is_dir()&&!t.is_symlink()).unwrap_or(false){if r{walk(&p,r,out)}}else if matches!(p.extension().and_then(|x|x.to_str()).unwrap_or("").to_lowercase().as_str(),"exe"|"lnk"){out.push(json!({"name":p.file_stem().unwrap_or_default().to_string_lossy(),"path":portable_paths::store(&base(), &p.to_string_lossy()),"category":"General","url":"","args":"","icon":"","cover":""}));}}}}let mut out=vec![];walk(&portable_paths::resolve(&base(), &folder),recursive,&mut out);out.sort_by_key(|v|v["name"].as_str().unwrap_or("").to_lowercase());out}
// Accept only actual application files. Conversion to a portable relative path
// happens in the backend, exactly like the file picker and folder scanner.
#[tauri::command] fn prepare_dropped(paths:Vec<String>)->Vec<Value>{
    let mut result=Vec::new();
    let mut seen=std::collections::HashSet::new();
    for raw in paths {
        let file=Path::new(&raw);
        if !file.is_file() {continue}
        let ext=file.extension().and_then(|e|e.to_str()).unwrap_or("");
        if !ext.eq_ignore_ascii_case("exe") && !ext.eq_ignore_ascii_case("lnk") {continue}
        let stored=portable_paths::store(&base(), &raw);
        if !seen.insert(stored.to_lowercase()) {continue}
        let name=file.file_stem().unwrap_or_default().to_string_lossy().to_string();
        result.push(application_entry(&name, &stored));
    }
    result
}
fn application_entry(name: &str, path: &str) -> Value {
    json!({"name":name,"path":path,"category":"General","url":"","args":"","icon":"","cover":""})
}
#[tauri::command] fn launch(path:String,args:String)->Result<(),String>{
    if installed_apps::is_shell_path(&path) {
        let id = installed_apps::package_id(&path).ok_or("Invalid Windows application ID")?;
        let windows = std::env::var_os("SystemRoot").ok_or("Windows directory unavailable")?;
        return Command::new(PathBuf::from(windows).join("explorer.exe"))
            .arg(format!("shell:AppsFolder\\{id}")).spawn().map(|_| ()).map_err(|e| e.to_string());
    }
    let absolute = portable_paths::resolve(&base(), &path);
    if !absolute.is_file(){return Err(format!("Application not found: {}", absolute.display()))}
    // Portable applications often depend on resources next to the executable.
    // Start-Process uses the actual executable folder as the working directory.
    let script="$p=$env:GHOST_PATH; $a=$env:GHOST_ARGS; $wd=Split-Path -Parent $p; if($a){Start-Process -FilePath $p -WorkingDirectory $wd -ArgumentList $a}else{Start-Process -FilePath $p -WorkingDirectory $wd}";
    hidden("powershell.exe").args(["-NoProfile","-NonInteractive","-Command",script])
        .env("GHOST_PATH",absolute).env("GHOST_ARGS",args).spawn().map(|_|()).map_err(|e|e.to_string())
}
#[tauri::command] fn website(url:String)->Result<(),String>{if !(url.starts_with("https://")||url.starts_with("http://")){return Err("Enter a valid Official Website URL".into())}hidden("rundll32.exe").args(["url.dll,FileProtocolHandler",&url]).spawn().map(|_|()).map_err(|e|e.to_string())}
#[tauri::command] fn icon(path:String,custom:String,refresh:bool,cache_only:bool)->Result<String,String>{use std::hash::{Hash,Hasher};let mut h=std::collections::hash_map::DefaultHasher::new();path.hash(&mut h);custom.hash(&mut h);
    if installed_apps::is_shell_path(&path) && custom.is_empty() { return Ok(String::new()); }
    let path=portable_paths::resolve(&base(), &path).to_string_lossy().into_owned();
    let custom=if custom.is_empty(){String::new()}else{portable_paths::resolve(&base(), &custom).to_string_lossy().into_owned()};let dir=base().join(".cache").join("icons");fs::create_dir_all(&dir).map_err(|e|e.to_string())?;let dest=dir.join(format!("{:x}.png",h.finish()));if cache_only&&!dest.exists(){return Ok(String::new())}if refresh||!dest.exists(){let script=include_str!("extract_icon.ps1");let result=hidden("powershell.exe").args(["-NoProfile","-NonInteractive","-Command",script]).env("GHOST_PATH",&path).env("GHOST_CUSTOM",&custom).env("GHOST_DEST",&dest).output().map_err(|e|e.to_string())?;if !result.status.success()&&!dest.exists(){return Ok(String::new())}}let bytes=fs::read(dest).map_err(|e|e.to_string())?;const B:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";let mut s=String::from("data:image/png;base64,");for c in bytes.chunks(3){let n=((c[0] as u32)<<16)|(( *c.get(1).unwrap_or(&0) as u32)<<8)|(*c.get(2).unwrap_or(&0) as u32);for i in 0..4{if i>c.len(){s.push('=')}else{s.push(B[((n>>(18-6*i))&63) as usize] as char)}}}Ok(s)}
fn read_cover(p: &Path) -> Result<(String, &'static str, Vec<u8>), String> {
    if !p.is_file(){return Err("Cover image not found".into())}
    let ext=p.extension().and_then(|e|e.to_str()).unwrap_or("").to_ascii_lowercase();
    let mime=match ext.as_str(){"png"=>"image/png","jpg"|"jpeg"=>"image/jpeg","webp"=>"image/webp","bmp"=>"image/bmp",_=>return Err("Unsupported cover image format".into())};
    let metadata=fs::metadata(p).map_err(|e|e.to_string())?;
    if metadata.len()>12*1024*1024{return Err("Cover image exceeds 12 MB".into())}
    let bytes=fs::read(p).map_err(|e|e.to_string())?;
    if bytes.len()>12*1024*1024{return Err("Cover image exceeds 12 MB".into())}
    Ok((ext, mime, bytes))
}

fn cache_image_at(base: &Path, path: &str, kind: &str) -> Result<String, String> {
    use std::{hash::{Hash, Hasher}, io::Write};
    let folder = match kind {
        "cover" => "covers",
        "background" => "backgrounds",
        _ => return Err("Invalid image category".into()),
    };
    let (ext, _, bytes) = read_cover(&portable_paths::resolve(base, path))?;
    let directory = base.join(".cache").join(folder);
    fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hash);
    let hash = hash.finish();
    for index in 0.. {
        let destination = directory.join(format!("{hash:016x}-{index}.{ext}"));
        match fs::OpenOptions::new().create_new(true).write(true).open(&destination) {
            Ok(mut file) => {
                if let Err(error) = file.write_all(&bytes) {
                    drop(file);
                    let _ = fs::remove_file(&destination);
                    return Err(error.to_string());
                }
                return Ok(portable_paths::store(base, &destination.to_string_lossy()));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                if fs::read(&destination).ok().as_deref() == Some(bytes.as_slice()) {
                    return Ok(portable_paths::store(base, &destination.to_string_lossy()));
                }
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    unreachable!()
}

#[tauri::command]
async fn cache_image(path: String, kind: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || cache_image_at(&base(), &path, &kind))
        .await.map_err(|e| e.to_string())?
}

#[cfg(test)]
#[test]
fn cached_images_use_portable_paths_and_reuse_identical_data() {
    let base = std::env::temp_dir().join(format!("ghost-image-cache-{}", std::process::id()));
    fs::create_dir(&base).unwrap();
    let image = base.join("sample.png");
    let bytes = include_bytes!("../../src/logo.png");
    fs::write(&image, bytes).unwrap();
    for (kind, folder) in [("cover", "covers"), ("background", "backgrounds")] {
        let cached = cache_image_at(&base, "sample.png", kind).unwrap();
        let destination = portable_paths::resolve(&base, &cached);
        assert!(Path::new(&cached).is_relative());
        assert_eq!(destination.parent().unwrap(), base.join(".cache").join(folder));
        assert_eq!(fs::read(&destination).unwrap(), bytes.as_slice());
        assert_eq!(cache_image_at(&base, "sample.png", kind).unwrap(), cached);
        fs::remove_file(destination).unwrap();
        fs::remove_dir(base.join(".cache").join(folder)).unwrap();
    }
    fs::remove_file(image).unwrap();
    fs::remove_dir(base.join(".cache")).unwrap();
    fs::remove_dir(base).unwrap();
}

#[tauri::command] fn cover_image(path:String)->Result<String,String>{
    let (_, mime, bytes) = read_cover(&portable_paths::resolve(&base(), &path))?;
    const B:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s=format!("data:{};base64,",mime);
    for c in bytes.chunks(3){let n=((c[0] as u32)<<16)|((*c.get(1).unwrap_or(&0) as u32)<<8)|(*c.get(2).unwrap_or(&0) as u32);for i in 0..4{if i>c.len(){s.push('=')}else{s.push(B[((n>>(18-6*i))&63) as usize] as char)}}}
    Ok(s)
}
fn main(){tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| { tray::restore(app); })).setup(|app| { window_state::install(app)?; tray::install(app)?; Ok(()) }).invoke_handler(tauri::generate_handler![top_bar::control_top_bar,tray::minimize_launcher,windows_tools::export_system_report,load,save,websites::website_metadata,websites::website_favicon,pick,scan,installed_apps::scan_windows_apps,prepare_dropped,launch,website,icon,cover_image,cache_image,window_state::dock_window,windows_tools::windows_dashboard,windows_tools::windows_telemetry,windows_tools::windows_startup,windows_tools::windows_startup_change,windows_tools::windows_tasks,windows_tools::windows_task_change,windows_tools::windows_cleanup,windows_tools::windows_appx,windows_tools::windows_appx_remove,windows_tools::windows_tweaks,windows_tools::windows_tweak_set,windows_tools::windows_undo_last,windows_tools::windows_restore_point]).run(tauri::generate_context!()).expect("launcher error");}
