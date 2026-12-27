//! Windows management tools for ghost_launcher. No operation runs without an explicit user action.
//! Every PowerShell program below is a constant; user-selected values are passed as environment variables.
use std::{path::PathBuf,process::Command,fs};
use serde_json::{Value,json};
#[cfg(windows)] use std::os::windows::process::CommandExt;
fn root()->PathBuf {if cfg!(debug_assertions){std::env::current_dir().unwrap().parent().unwrap_or(std::path::Path::new(".")).to_path_buf()}else{std::env::current_exe().unwrap().parent().unwrap().to_path_buf()}}
fn ps(script:&str, envs:&[(&str,String)])->Result<Value,String>{
    #[cfg(not(windows))] {let _=(script,envs);return Err("Windows Tools require Windows".into());}
    #[cfg(windows)] {
        let mut command=Command::new("powershell.exe");command.creation_flags(0x08000000);
        command.args(["-NoLogo","-NoProfile","-NonInteractive","-ExecutionPolicy","Bypass","-Command",script]);
        for (k,v) in envs {command.env(k,v);}
        let result=command.output().map_err(|e|e.to_string())?;
        let out=String::from_utf8_lossy(&result.stdout);
        if !result.status.success(){let err=String::from_utf8_lossy(&result.stderr);return Err(format!("{} {}",err.trim(),out.trim()).trim().to_string());}
        serde_json::from_str(out.trim()).map_err(|e|format!("Windows tool output: {e}: {}",out.chars().take(500).collect::<String>()))
    }
}
#[tauri::command]
pub async fn windows_dashboard()->Result<Value,String>{
    tauri::async_runtime::spawn_blocking(||ps(include_str!("system_info.ps1"),&[])).await.map_err(|e|e.to_string())?
}
#[tauri::command]
pub async fn export_system_report(format:String,content:String)->Result<bool,String>{
    if !["txt","json"].contains(&format.as_str()){return Err("Unsupported report format".into())}
    let path=rfd::AsyncFileDialog::new().add_filter("System report",&[format.as_str()]).set_file_name(format!("ghost-system-report.{}",format)).save_file().await;
    if let Some(path)=path{fs::write(path.path(),content).map_err(|e|e.to_string())?;Ok(true)}else{Ok(false)}
}
#[tauri::command]
pub fn windows_telemetry()->Result<Value,String>{ps(r#"
$ErrorActionPreference='Stop'
$cpuLoad=$null;$gpuLoad=$null;$cpuTemp=$null;$gpuTemp=$null;$source='Unavailable';$sensorList=@()
try{$c=@(Get-CimInstance -ClassName Win32_Processor -ErrorAction Stop);if($c.Count -gt 0){$cpuLoad=[math]::Round((($c | Measure-Object -Property LoadPercentage -Average).Average),1)}}catch{}
# Hardware sensors: LibreHardwareMonitor / OpenHardwareMonitor expose temperatures through WMI.
foreach($namespace in @('root\LibreHardwareMonitor','root\OpenHardwareMonitor')){
 try{
  $sensors=@(Get-CimInstance -Namespace $namespace -ClassName Sensor -ErrorAction Stop)
  if($sensors.Count -eq 0){continue}
  $source=if($namespace -like '*Libre*'){'LibreHardwareMonitor'}else{'OpenHardwareMonitor'}
  # Return all exposed sensors with stable identifiers. Do not invent missing readings.
  foreach($sensor in $sensors){
   $sensorType=[string]$sensor.SensorType
   if($sensorType -notin @('Temperature','Fan','Load')){continue}
   $rawValue=$null
   try{$rawValue=[double]$sensor.Value}catch{continue}
   if([double]::IsNaN($rawValue) -or [double]::IsInfinity($rawValue)){continue}
   $sensorId=[string]$sensor.Identifier
   if([string]::IsNullOrWhiteSpace($sensorId)){continue}
   $sensorList+=@{id=$sensorId;name=[string]$sensor.Name;type=$sensorType;value=[math]::Round($rawValue,1)}
  }
  $cpuSensors=@($sensors | Where-Object { $_.SensorType -eq 'Temperature' -and (($_.Identifier -match '/cpu/') -or ($_.Name -match 'CPU|Package|Tctl|Tdie')) })
  $gpuSensors=@($sensors | Where-Object { $_.SensorType -eq 'Temperature' -and (($_.Identifier -match '/gpu/') -or ($_.Name -match 'GPU')) })
  $cp=@($cpuSensors | Where-Object {$_.Name -match 'Package|Tctl|Tdie|Core Average|CPU Core'} | Select-Object -First 1)
  if(!$cp){$cp=@($cpuSensors | Select-Object -First 1)}
  if($cp.Count -gt 0){$cpuTemp=[math]::Round([double]$cp[0].Value,1)}
  $gp=@($gpuSensors | Where-Object {$_.Name -match 'Core|Hot Spot|GPU Temperature'} | Select-Object -First 1)
  if(!$gp){$gp=@($gpuSensors | Select-Object -First 1)}
  if($gp.Count -gt 0){$gpuTemp=[math]::Round([double]$gp[0].Value,1)}
  $gpuLoadSensor=@($sensors | Where-Object {$_.SensorType -eq 'Load' -and ($_.Identifier -match '/gpu/') -and ($_.Name -match 'Core|GPU Core|GPU Total')} | Select-Object -First 1)
  if($gpuLoadSensor.Count -gt 0){$gpuLoad=[math]::Round([double]$gpuLoadSensor[0].Value,1)}
  break
 }catch{}
}
# Windows GPU Engine counters do not require a separate sensor application.
if($null -eq $gpuLoad){
 try{
  $samples=(Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction Stop).CounterSamples
  $engines=@($samples | Where-Object { $_.InstanceName -match 'engtype_3D' })
  if($engines.Count -gt 0){$gpuLoad=[math]::Round([math]::Min(100,[math]::Max(0,(($engines | Measure-Object -Property CookedValue -Sum).Sum))),1)}
 }catch{}
}
@{timestamp=[DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds();cpuLoad=$cpuLoad;gpuLoad=$gpuLoad;cpuTemp=$cpuTemp;gpuTemp=$gpuTemp;temperatureSource=$source;sensors=@($sensorList)} | ConvertTo-Json -Compress -Depth 3
"#,&[])}
#[tauri::command]
pub fn windows_startup()->Result<Value,String>{ps(r#"
$ErrorActionPreference='Stop'; $items=@()
foreach($src in @(@{path='HKCU:\Software\Microsoft\Windows\CurrentVersion\Run';scope='Current user';kind='registry'},@{path='HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run';scope='All users';kind='registry'},@{path='HKCU:\Software\ghost_launcher\DisabledStartup';scope='Disabled by ghost_launcher';kind='disabled'})) {
 if(Test-Path $src.path){$p=Get-ItemProperty -LiteralPath $src.path;foreach($v in $p.PSObject.Properties){if($v.Name -notmatch '^PS(ParentPath|Path|ChildName|Drive|Provider)$'){$items+=@{name=$v.Name;command=[string]$v.Value;scope=$src.scope;kind=$src.kind}}}}
}
foreach($x in @(@{path=[Environment]::GetFolderPath('Startup');scope='Current user startup folder'},@{path=[Environment]::GetFolderPath('CommonStartup');scope='All users startup folder'})){if(Test-Path $x.path){foreach($f in Get-ChildItem -LiteralPath $x.path -File -ErrorAction SilentlyContinue){$items+=@{name=$f.Name;command=$f.FullName;scope=$x.scope;kind='shortcut'}}}}
ConvertTo-Json -InputObject @($items) -Depth 4 -Compress
"#,&[])}
#[tauri::command]
pub fn windows_startup_change(name:String,enable:bool)->Result<Value,String>{
 if name.trim().is_empty()||name.len()>255{return Err("Invalid startup item".into())}
 ps(r#"
$ErrorActionPreference='Stop';$on='HKCU:\Software\Microsoft\Windows\CurrentVersion\Run';$off='HKCU:\Software\ghost_launcher\DisabledStartup';$n=$env:GHOST_NAME
if($env:GHOST_ENABLE -eq 'true'){$source=$off;$dest=$on}else{$source=$on;$dest=$off}
if(!(Test-Path $source)){throw 'Startup item not found'}
$p=Get-ItemProperty -LiteralPath $source -Name $n -ErrorAction Stop;$v=[string]$p.$n
if(!(Test-Path $dest)){New-Item -Path $dest -Force | Out-Null}
New-ItemProperty -LiteralPath $dest -Name $n -Value $v -PropertyType String -Force | Out-Null
Remove-ItemProperty -LiteralPath $source -Name $n -ErrorAction Stop
@{ok=$true} | ConvertTo-Json -Compress
"#,&[("GHOST_NAME",name),("GHOST_ENABLE",enable.to_string())])
}
#[tauri::command]
pub fn windows_tasks()->Result<Value,String>{ps(r#"
$ErrorActionPreference='Stop'
$items=@(Get-ScheduledTask | Select-Object -First 300 | ForEach-Object { @{name=$_.TaskName;path=$_.TaskPath;state=[string]$_.State;enabled=$_.Settings.Enabled} })
ConvertTo-Json -InputObject @($items) -Compress -Depth 4
"#,&[])}
#[tauri::command]
pub fn windows_task_change(name:String,path:String,action:String)->Result<Value,String>{
 if !["Enable","Disable","Run","Stop"].contains(&action.as_str()){return Err("Unsupported scheduled task operation".into())}
 if name.is_empty()||name.len()>300||path.len()>400{return Err("Invalid task identity".into())}
 ps(r#"
$ErrorActionPreference='Stop';$n=$env:GHOST_NAME;$p=$env:GHOST_PATH
$t=Get-ScheduledTask -TaskName $n -TaskPath $p -ErrorAction Stop
switch($env:GHOST_ACTION){'Enable'{$t | Enable-ScheduledTask | Out-Null};'Disable'{$t | Disable-ScheduledTask | Out-Null};'Run'{$t | Start-ScheduledTask};'Stop'{$t | Stop-ScheduledTask}}
@{ok=$true} | ConvertTo-Json -Compress
"#,&[("GHOST_NAME",name),("GHOST_PATH",path),("GHOST_ACTION",action)])
}
#[tauri::command]
pub async fn windows_cleanup(preview:bool, selected:Option<Vec<String>>)->Result<Value,String>{
 let ids=selected.unwrap_or_default();
 let allowed=["TempFiles","SystemTemp","WindowsUpdate","Prefetch","Thumbnails","RecycleBin","ErrorReports","OldWindowsInstallation"];
 if !preview && ids.is_empty(){return Err("Select at least one cleanup category".into())}
 if ids.iter().any(|id|!allowed.contains(&id.as_str())){return Err("Invalid cleanup category".into())}
 let json=serde_json::to_string(&ids).map_err(|e|e.to_string())?;
 tauri::async_runtime::spawn_blocking(move ||
     ps(include_str!("disk_cleanup.ps1"),&[("GHOST_PREVIEW",preview.to_string()),("GHOST_CLEANUP_IDS",json)])
 ).await.map_err(|e| e.to_string())?
}
#[tauri::command]
pub fn windows_appx()->Result<Value,String>{ps(r#"
$ErrorActionPreference='Stop'
$items=@(Get-AppxPackage | Where-Object { -not $_.IsFramework -and -not $_.NonRemovable } | Sort-Object Name | Select-Object -First 350 | ForEach-Object { @{name=$_.Name;fullName=$_.PackageFullName;publisher=$_.Publisher;version=[string]$_.Version} })
ConvertTo-Json -InputObject @($items) -Depth 4 -Compress
"#,&[])}
#[tauri::command]
pub fn windows_appx_remove(full_name:String)->Result<Value,String>{
 if full_name.len()<6||full_name.len()>500||!full_name.contains('_'){return Err("Invalid package name".into())}
 ps(r#"
$ErrorActionPreference='Stop';$p=Get-AppxPackage -PackageTypeFilter Main | Where-Object {$_.PackageFullName -eq $env:GHOST_PACKAGE} | Select-Object -First 1
if(!$p -or $p.NonRemovable -or $p.IsFramework){throw 'Package not found or protected'}
Remove-AppxPackage -Package $p.PackageFullName -ErrorAction Stop
@{ok=$true} | ConvertTo-Json -Compress
"#,&[("GHOST_PACKAGE",full_name)])
}
// All changes are user-selected, explicitly reversible HKCU registry settings.
// on = value to apply when checked; off = value when unchecked.
// No security software, Windows Update, Defender or critical system services are modified.
struct Tweak {id:&'static str,category:&'static str,label:&'static str,description:&'static str,key:&'static str,name:&'static str,on:i32,off:i32,risk:&'static str}
const TWEAKS:&[Tweak]=&[
 Tweak{id:"file_extensions",category:"Explorer",label:"Show file extensions",description:"Display extensions of known file types",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"HideFileExt",on:0,off:1,risk:"Low"},
 Tweak{id:"hidden_files",category:"Explorer",label:"Show hidden files",description:"Display hidden items in Explorer",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"Hidden",on:1,off:2,risk:"Low"},
 Tweak{id:"system_files",category:"Explorer",label:"Show protected system files",description:"Expose protected files; avoid editing them",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"ShowSuperHidden",on:1,off:0,risk:"Moderate"},
 Tweak{id:"compact_explorer",category:"Explorer",label:"Compact Explorer view",description:"Reduce spacing between Explorer items",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"UseCompactMode",on:1,off:0,risk:"Low"},
 Tweak{id:"explorer_thispc",category:"Explorer",label:"Open Explorer to This PC",description:"Instead of Quick access / Home",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"LaunchTo",on:1,off:2,risk:"Low"},
 Tweak{id:"separate_process",category:"Explorer",label:"Separate folder processes",description:"Open folder windows in separate processes",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"SeparateProcess",on:1,off:0,risk:"Low"},
 Tweak{id:"check_boxes",category:"Explorer",label:"Item check boxes",description:"Show selection check boxes in Explorer",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"AutoCheckSelect",on:1,off:0,risk:"Low"},
 Tweak{id:"show_recycle",category:"Desktop",label:"Show Recycle Bin",description:"Show Recycle Bin icon on desktop",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\HideDesktopIcons\\NewStartPanel",name:"{645FF040-5081-101B-9F08-00AA002F954E}",on:0,off:1,risk:"Low"},
 Tweak{id:"show_thispc",category:"Desktop",label:"Show This PC",description:"Show This PC icon on desktop",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\HideDesktopIcons\\NewStartPanel",name:"{20D04FE0-3AEA-1069-A2D8-08002B30309D}",on:0,off:1,risk:"Low"},
 Tweak{id:"show_network",category:"Desktop",label:"Show Network",description:"Show Network desktop icon",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\HideDesktopIcons\\NewStartPanel",name:"{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}",on:0,off:1,risk:"Low"},
 Tweak{id:"show_controlpanel",category:"Desktop",label:"Show Control Panel",description:"Show Control Panel icon on desktop",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\HideDesktopIcons\\NewStartPanel",name:"{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}",on:0,off:1,risk:"Low"},
 Tweak{id:"dark_apps",category:"Appearance",label:"Dark app mode",description:"Windows apps use dark theme",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",name:"AppsUseLightTheme",on:0,off:1,risk:"Low"},
 Tweak{id:"dark_system",category:"Appearance",label:"Dark system mode",description:"Windows system surfaces use dark theme",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",name:"SystemUsesLightTheme",on:0,off:1,risk:"Low"},
 Tweak{id:"transparency",category:"Appearance",label:"Transparency effects",description:"Windows transparent surfaces",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",name:"EnableTransparency",on:1,off:0,risk:"Low"},
 Tweak{id:"taskbar_left",category:"Taskbar",label:"Left-align taskbar",description:"Windows 11 taskbar alignment",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"TaskbarAl",on:0,off:1,risk:"Low"},
 Tweak{id:"hide_widgets",category:"Taskbar",label:"Hide Widgets",description:"Hide taskbar Widgets button",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"TaskbarDa",on:0,off:1,risk:"Low"},
 Tweak{id:"hide_taskview",category:"Taskbar",label:"Hide Task View",description:"Hide Task View taskbar button",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"ShowTaskViewButton",on:0,off:1,risk:"Low"},
 Tweak{id:"taskbar_search",category:"Taskbar",label:"Hide taskbar search",description:"Windows taskbar search button",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Search",name:"SearchboxTaskbarMode",on:0,off:1,risk:"Low"},
 Tweak{id:"taskbar_seconds",category:"Taskbar",label:"Show clock seconds",description:"Display seconds in taskbar clock",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"ShowSecondsInSystemClock",on:1,off:0,risk:"Low"},
 Tweak{id:"end_task",category:"Taskbar",label:"End Task context menu",description:"Windows 11 taskbar End Task option",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced\\TaskbarDeveloperSettings",name:"TaskbarEndTask",on:1,off:0,risk:"Low"},
 Tweak{id:"clipboard_history",category:"Preferences",label:"Clipboard history",description:"Win+V clipboard history",key:"HKCU:\\Software\\Microsoft\\Clipboard",name:"EnableClipboardHistory",on:1,off:0,risk:"Low"},
 Tweak{id:"snap_assist",category:"Preferences",label:"Snap Assist",description:"Suggest additional windows while snapping",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"SnapAssist",on:1,off:0,risk:"Low"},
 Tweak{id:"window_shake",category:"Preferences",label:"Window shake",description:"Shake window to minimize others",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",name:"DisallowShaking",on:0,off:1,risk:"Low"},
 Tweak{id:"toast_notifications",category:"Preferences",label:"Toast notifications",description:"Enable application notifications",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\PushNotifications",name:"ToastEnabled",on:1,off:0,risk:"Low"},
 Tweak{id:"suggested_content",category:"Privacy",label:"Hide suggested content",description:"Reduce Windows suggested content in Settings",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager",name:"SubscribedContent-338393Enabled",on:0,off:1,risk:"Low"},
 Tweak{id:"advertising_id",category:"Privacy",label:"Disable advertising ID",description:"Stop app advertising identifier for current user",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo",name:"Enabled",on:0,off:1,risk:"Low"},
 Tweak{id:"content_suggestions",category:"Privacy",label:"Disable content suggestions",description:"Turn off Windows content suggestions",key:"HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager",name:"SoftLandingEnabled",on:0,off:1,risk:"Low"},
 Tweak{id:"game_dvr",category:"Gaming",label:"Disable background game recording",description:"Turn off Game DVR AppCapture",key:"HKCU:\\System\\GameConfigStore",name:"GameDVR_Enabled",on:0,off:1,risk:"Low"},
 Tweak{id:"game_bar",category:"Gaming",label:"Hide Game Bar startup panel",description:"Suppress Game Bar startup panel",key:"HKCU:\\Software\\Microsoft\\GameBar",name:"ShowStartupPanel",on:0,off:1,risk:"Moderate"},
 Tweak{id:"game_mode",category:"Gaming",label:"Enable Game Mode",description:"Prefer Windows Game Mode",key:"HKCU:\\Software\\Microsoft\\GameBar",name:"AllowAutoGameMode",on:1,off:0,risk:"Low"},
 Tweak{id:"mouse_acceleration",category:"Gaming",label:"Disable mouse acceleration",description:"Mouse speed enhancement may require sign out",key:"HKCU:\\Control Panel\\Mouse",name:"MouseSpeed",on:0,off:1,risk:"Low"},
 Tweak{id:"menu_delay",category:"Performance",label:"Reduce menu delay",description:"Reduce Windows menu animation delay (ms)",key:"HKCU:\\Control Panel\\Desktop",name:"MenuShowDelay",on:0,off:400,risk:"Low"},
];
fn tweak(id:&str)->Result<&'static Tweak,String>{TWEAKS.iter().find(|t|t.id==id).ok_or_else(||"Unknown tweak".to_string())}
#[tauri::command]
pub fn windows_tweaks()->Result<Value,String>{
 let catalog:Vec<Value>=TWEAKS.iter().map(|t|json!({"id":t.id,"category":t.category,"label":t.label,"description":t.description,"risk":t.risk,"key":t.key,"name":t.name,"on":t.on,"off":t.off})).collect();
 let items=ps(r#"
$ErrorActionPreference='Stop';$catalog=ConvertFrom-Json -InputObject $env:GHOST_TWEAKS
$out=@(foreach($t in $catalog){$v=$null;$exists=$false;try{$obj=Get-ItemProperty -LiteralPath $t.key -Name $t.name -ErrorAction Stop;$v=$obj.($t.name);$exists=$true}catch{};@{id=$t.id;exists=$exists;value=$v;enabled=($exists -and ([string]$v -eq [string]$t.on))}})
ConvertTo-Json -InputObject @($out) -Depth 4 -Compress
"#,&[("GHOST_TWEAKS",serde_json::to_string(&catalog).map_err(|e|e.to_string())?)])?;
 Ok(json!({"catalog":catalog,"states":items}))
}
#[tauri::command]
pub fn windows_tweak_set(id:String,enable:bool)->Result<Value,String>{
 let t=tweak(&id)?;let journal=root().join(".cache").join("revert").join("tweaks.jsonl");
 fs::create_dir_all(journal.parent().ok_or("No journal directory")?).map_err(|e|e.to_string())?;
 ps(r#"
$ErrorActionPreference='Stop';$key=$env:GHOST_KEY;$name=$env:GHOST_VALUE_NAME;$id=$env:GHOST_ID;$journal=$env:GHOST_JOURNAL
$existing=$false;$old=$null;$oldKind='DWord'
try{$oldKind=([Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser,[Microsoft.Win32.RegistryView]::Default).OpenSubKey(($key -replace '^HKCU:\\',''))).GetValueKind($name).ToString()}catch{}
try{$obj=Get-ItemProperty -LiteralPath $key -Name $name -ErrorAction Stop;$old=$obj.$name;$existing=$true}catch{}
@{id=$id;key=$key;name=$name;exists=$existing;old=$old;kind=$oldKind;time=[DateTime]::UtcNow.ToString('o')} | ConvertTo-Json -Compress | Add-Content -LiteralPath $journal -Encoding Ascii
if(!(Test-Path -LiteralPath $key)){New-Item -Path $key -Force | Out-Null}
New-ItemProperty -LiteralPath $key -Name $name -Value ([int]$env:GHOST_VALUE) -PropertyType $(if($id -eq 'menu_delay'){'String'}else{'DWord'}) -Force | Out-Null
@{ok=$true;id=$id} | ConvertTo-Json -Compress
"#,&[("GHOST_KEY",t.key.to_string()),("GHOST_VALUE_NAME",t.name.to_string()),("GHOST_ID",id),("GHOST_JOURNAL",journal.to_string_lossy().to_string()),("GHOST_VALUE",(if enable {t.on} else {t.off}).to_string())])
}
#[tauri::command]
pub fn windows_undo_last()->Result<Value,String>{
 let path=root().join(".cache").join("revert").join("tweaks.jsonl");
 if !path.exists(){return Err("No reversible changes recorded".into())}
 // Execute only the latest operation; the journal is popped after success.
 let raw=fs::read_to_string(&path).map_err(|e|e.to_string())?;
 let mut lines:Vec<&str>=raw.lines().filter(|l|!l.trim().is_empty()).collect();
 let last:Value=serde_json::from_str(lines.last().ok_or("No changes recorded")?).map_err(|e|e.to_string())?;
 let id=last["id"].as_str().ok_or("Invalid journal entry")?;let t=tweak(id)?;
 let result=ps(r#"
$ErrorActionPreference='Stop';$k=$env:GHOST_KEY;$n=$env:GHOST_NAME
if($env:GHOST_EXISTED -eq 'true'){
 if(!(Test-Path -LiteralPath $k)){New-Item -Path $k -Force | Out-Null}
 New-ItemProperty -LiteralPath $k -Name $n -Value $env:GHOST_OLD -PropertyType $env:GHOST_KIND -Force | Out-Null
}else{if(Test-Path -LiteralPath $k){Remove-ItemProperty -LiteralPath $k -Name $n -ErrorAction SilentlyContinue}}
@{ok=$true} | ConvertTo-Json -Compress
"#,&[("GHOST_KEY",t.key.to_string()),("GHOST_NAME",t.name.to_string()),("GHOST_EXISTED",last["exists"].as_bool().unwrap_or(false).to_string()),("GHOST_OLD",if last["old"].is_string(){last["old"].as_str().unwrap_or("").to_string()}else{last["old"].to_string()}),("GHOST_KIND",last["kind"].as_str().unwrap_or("DWord").to_string())])?;
 lines.pop();fs::write(&path,if lines.is_empty(){String::new()}else{format!("{}\n",lines.join("\n"))}).map_err(|e|e.to_string())?;
 Ok(result)
}
#[tauri::command]
pub fn windows_restore_point()->Result<Value,String>{ps(r#"
$ErrorActionPreference='Stop'
Checkpoint-Computer -Description 'ghost_launcher before Windows changes' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop
@{ok=$true} | ConvertTo-Json -Compress
"#,&[])}
