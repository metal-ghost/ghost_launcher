//! Website title and favicon discovery; saved in a portable disk cache.
//! All fetching is opt-in (when the user saves a website). No remote API keys.
use std::{fs,hash::{Hash,Hasher},path::{Path,PathBuf},process::{Command,Stdio}};
use serde_json::{json,Value};
#[cfg(windows)] use std::os::windows::process::CommandExt;

fn cache_key(url:&str)->String{
    let mut hasher=std::collections::hash_map::DefaultHasher::new();
    url.hash(&mut hasher);
    format!("{:016x}",hasher.finish())
}
fn cache_paths(base:&Path,url:&str)->(PathBuf,PathBuf){
    let directory=base.join(".cache").join("favicons");
    let name=cache_key(url);
    (directory.join(format!("{name}.bin")),directory.join(format!("{name}.mime")))
}
fn validate_url(url:&str)->Result<(),String>{
    if !(url.starts_with("https://")||url.starts_with("http://")) {return Err("Website URL must begin with https:// or http://".into())}
    if url.len()>2048 || url.chars().any(|c|c.is_control()) {return Err("Invalid URL".into())}
    Ok(())
}
fn encode(bytes:&[u8])->String{
    const B:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output=String::with_capacity((bytes.len()+2)/3*4);
    for c in bytes.chunks(3){
        let n=((c[0] as u32)<<16)|((*c.get(1).unwrap_or(&0) as u32)<<8)|(*c.get(2).unwrap_or(&0) as u32);
        for i in 0..4{if i>c.len(){output.push('=')}else{output.push(B[((n>>(18-6*i))&63) as usize] as char)}}
    }
    output
}
fn favicon_data(base:&Path,url:&str)->String{
    let (binary,mime)=cache_paths(base,url);
    let Ok(data)=fs::read(binary) else{return String::new()};
    if data.is_empty()||data.len()>512*1024{return String::new()}
    let mime=fs::read_to_string(mime).unwrap_or_default();
    if !matches!(mime.trim(),"image/png"|"image/x-icon"|"image/vnd.microsoft.icon"|"image/jpeg"|"image/gif"|"image/webp"|"image/svg+xml") {return String::new()}
    format!("data:{};base64,{}",mime.trim(),encode(&data))
}
#[tauri::command]
pub(crate) fn website_favicon(url:String)->Result<String,String>{
    validate_url(&url)?;
    Ok(favicon_data(&super::base(),&url))
}
#[tauri::command]
pub(crate) fn website_metadata(url:String)->Result<Value,String>{
    validate_url(&url)?;
    let base=super::base();
    let (image,mime)=cache_paths(&base,&url);
    let dir=image.parent().ok_or("Invalid cache path")?;
    fs::create_dir_all(dir).map_err(|e|e.to_string())?;
    // Environment variables avoid PowerShell interpolation of untrusted website URLs.
    let mut command=Command::new("powershell.exe");
    command.args(["-NoProfile","-NonInteractive","-ExecutionPolicy","Bypass","-Command",include_str!("website_metadata.ps1")]);
    command.env("GHOST_SITE_URL",&url).env("GHOST_FAVICON_DEST",&image).env("GHOST_FAVICON_MIME",&mime);
    command.stdin(Stdio::null());
    #[cfg(windows)]{command.creation_flags(0x08000000);}
    let output=command.output().map_err(|e|e.to_string())?;
    // Failure to reach a site must not prevent adding it to the launcher.
    let title=if output.status.success(){String::from_utf8_lossy(&output.stdout).trim().to_owned()}else{String::new()};
    Ok(json!({"title":title,"favicon":favicon_data(&base,&url)}))
}
