import React,{useEffect,useMemo,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import './windows.css';
import SystemInfo from './system-info';

const sections=['Dashboard','Windows Customize','Optimizer','Gaming','Startup','Scheduled Tasks','Disk Cleanup','Bloatware','Backups'];
const api=(name:string,args:any={})=>invoke<any>(name,args);
const human=(e:any)=>String(e?.message||e||'Unknown Windows error');
const bytesText=(n:number)=>n>=1073741824?`${(n/1073741824).toFixed(2)} GB`:n>=1048576?`${(n/1048576).toFixed(1)} MB`:n>=1024?`${(n/1024).toFixed(1)} KB`:`${n||0} B`;
export default function WindowsTools(){
 const [section,setSection]=useState('Dashboard'),[data,setData]=useState<any>(null),[tweaks,setTweaks]=useState<any[]>([]),[states,setStates]=useState<Record<string,any>>({}),[filter,setFilter]=useState(''),[loading,setLoading]=useState(false),[error,setError]=useState(''),[info,setInfo]=useState(''),[cleanupSelected,setCleanupSelected]=useState<string[]>([]);
 const requestId=useRef(0);
 const fetchSection=async(target=section)=>{
  const map:Record<string,string>={'Dashboard':'windows_dashboard','Startup':'windows_startup','Scheduled Tasks':'windows_tasks','Disk Cleanup':'windows_cleanup','Bloatware':'windows_appx','Windows Customize':'windows_tweaks','Optimizer':'windows_tweaks','Gaming':'windows_tweaks'};
  const request=++requestId.current;
  if(!map[target]){setLoading(false);return;}
  setLoading(true);setError('');
  try {const result=await api(map[target],target==='Disk Cleanup'?{preview:true,selected:[]}:{});if(request!==requestId.current)return;setData(result);
   if(['Windows Customize','Optimizer','Gaming'].includes(target)){
    setTweaks(result.catalog||[]);setStates(Object.fromEntries((result.states||[]).map((t:any)=>[t.id,t])));
   }
  }catch(e){if(request===requestId.current)setError(human(e))}finally{if(request===requestId.current)setLoading(false)}
 };
 useEffect(()=>{fetchSection(section)},[section]);
 const action=async(name:string,args:any,description:string,warning:string='',refresh=true)=>{
  if(!window.confirm(`${description}\n\n${warning||'This action will change Windows settings. Continue?'}`))return;
  setLoading(true);setInfo('');setError('');
  try{const r=await api(name,args);setInfo(`${description}: completed${r?.removed!==undefined?` (${r.removed} files removed, ${r.failed} skipped)`:''}.`);if(refresh)await fetchSection(section)}
  catch(e){setError(human(e))}finally{setLoading(false)}
 };
 const cleanupItems:any[] = section==='Disk Cleanup' && Array.isArray(data?.categories)?data.categories:[];
 const selectableCleanup = cleanupItems.filter(x=>x.available && x.fileCount>0);
 const selectedCleanup = selectableCleanup.filter(x=>cleanupSelected.includes(x.id));
 const selectedBytes = selectedCleanup.reduce((sum,x)=>sum+x.sizeBytes,0);
 const changeCleanupSelection=(id:string,checked:boolean)=>setCleanupSelected(prev=>checked?[...prev.filter(x=>x!==id),id]:prev.filter(x=>x!==id));
 const cleanSelected=async()=>{
  const ids=selectedCleanup.map(x=>x.id);
  if(!ids.length)return;
  const labels=selectedCleanup.map(x=>`• ${x.name} (${bytesText(x.sizeBytes)})`).join('\n');
  const dangerous=selectedCleanup.filter(x=>x.risk==='High');
  const warning=dangerous.length?`\n\nHIGH RISK: ${dangerous.map(x=>x.name).join(', ')}. These can contain personal files and are not recoverable using Undo.`:'';
  if(!window.confirm(`Permanently delete selected cleanup items?\n\n${labels}\n\nEstimated size: ${bytesText(selectedBytes)}.\nThis cannot be undone. Some locations require Administrator permissions.${warning}`))return;
  if(dangerous.length && !window.confirm('Final confirmation: delete high-risk items permanently?'))return;
  setLoading(true);setError('');setInfo('');
  try{
   const result=await api('windows_cleanup',{preview:false,selected:ids});
   const outcomes:any[]=Array.isArray(result?.categories)?result.categories:[];
   const affected=ids.map(id=>outcomes.find(x=>x.id===id&&x.cleaned===true));
   if(result?.preview!==false || affected.some(x=>!x)){
    throw new Error('Windows did not return a cleanup result for every selected category. Rescan and try again.');
   }
   const denied=affected.reduce((n,x)=>n+(x.accessDenied||0),0);
   const details=[
    ...affected.map(x=>{
     if(!x.available)return `${x.name}: location no longer exists.`;
     if(!x.fileCount&&!x.failed)return `${x.name}: no eligible items remained when cleanup started.`;
     const counts=[`${x.removed} removed`];
     if(x.failed)counts.push(`${x.failed} skipped or failed`);
     if(x.inUse)counts.push(`${x.inUse} in use`);
     if(x.error)counts.push(x.error);
     return `${x.name}: ${counts.join(', ')}.`;
    }),
    denied>0?`Access denied: ${denied}. ${result.isAdministrator?'Windows still restricts these items.':'Close ghost_launcher and reopen it with Run as administrator for protected locations.'}`:'',
   ];
   setInfo(details.filter(Boolean).join(' · '));
   setCleanupSelected([]);
   const scan=await api('windows_cleanup',{preview:true,selected:[]});setData(scan);
  }catch(e){setError(human(e))}finally{setLoading(false)}
 };
 const visibleTweaks=useMemo(()=>tweaks.filter(t=> section==='Gaming'?t.category==='Gaming':section==='Optimizer'?['Performance','Privacy','Gaming'].includes(t.category):!['Performance','Privacy','Gaming'].includes(t.category)).filter(t=>(t.label+' '+t.description+' '+t.category).toLowerCase().includes(filter.toLowerCase())),[tweaks,section,filter]);
 const toggleTweak=async(t:any)=>{const next=!states[t.id]?.enabled;await action('windows_tweak_set',{id:t.id,enable:next},`${next?'Apply':'Change back'}: ${t.label}`,`Risk: ${t.risk}. An undo record will be saved. Some changes require sign-out or Explorer restart.`)};
 const filtered=(Array.isArray(data)?data:[]).filter((x:any)=>JSON.stringify(x).toLowerCase().includes(filter.toLowerCase()));
 return <div className="windows-tools">
  <div className="wt-header"><div><h1>Windows Tools</h1><p>Optional tools inspired by optimizerDuck. No automatic changes are applied.</p></div><button onClick={()=>fetchSection(section)} disabled={loading}>↻ Refresh</button></div>
  <div className="wt-layout"><div className="wt-side">{sections.map(s=><button key={s} onClick={()=>{setFilter('');setData(null);setSection(s)}} className={s===section?'active':''}>{s}</button>)}</div><div className="wt-content">
  <div className="wt-bar"><h2>{section}</h2>{!['Dashboard','Disk Cleanup','Backups'].includes(section)&&<input value={filter} onChange={e=>setFilter(e.target.value)} placeholder="Filter items..."/>}</div>
  {error&&<div className="wt-error">{error}<button onClick={()=>setError('')}>Dismiss</button></div>}{info&&<div className="wt-info">{info}</div>}{loading&&<p className="wt-muted">Working…</p>}
  {section==='Dashboard'&&data&&<SystemInfo data={data} onError={setError} onInfo={setInfo}/>}
  {['Windows Customize','Optimizer','Gaming'].includes(section)&&<><p className="wt-muted">Changes are saved in a reversible journal next to the executable. Actual behavior depends on your Windows version; some settings require a sign-out or restart.</p>{['Explorer','Desktop','Appearance','Taskbar','Preferences','Privacy','Gaming','Performance'].filter(g=>visibleTweaks.some(t=>t.category===g)).map(group=><div key={group} className="wt-panel"><h3>{group}</h3>{visibleTweaks.filter(t=>t.category===group).map(t=><div className="wt-item" key={t.id}><div><b>{t.label}</b><small>{t.description} · {t.risk} risk</small></div><button className={states[t.id]?.enabled?'wt-enabled':''} disabled={loading} onClick={()=>toggleTweak(t)}>{states[t.id]?.enabled?'Enabled':'Disabled / default'}</button></div>)}</div>)}</>}
  {section==='Startup'&&<><p className="wt-muted">Current-user Run entries can be disabled or restored. System-wide entries and Startup-folder shortcuts are read-only to avoid accidental damage.</p>{filtered.map((x:any,i:number)=><div className="wt-item" key={i}><div><b>{x.name}</b><small>{x.scope} · {x.command}</small></div>{['registry','disabled'].includes(x.kind)&&x.scope!=='All users'&&<button disabled={loading} onClick={()=>action('windows_startup_change',{name:x.name,enable:x.kind==='disabled'},`${x.kind==='disabled'?'Restore':'Disable'} startup entry: ${x.name}`)}>{x.kind==='disabled'?'Restore':'Disable'}</button>}</div>)}</>}
  {section==='Scheduled Tasks'&&<><p className="wt-muted">Up to 300 tasks are shown. Some operations need administrator access. Deletion is intentionally excluded.</p>{filtered.map((x:any,i:number)=><div className="wt-item" key={i}><div><b>{x.path}{x.name}</b><small>State: {x.state} · {x.enabled?'Enabled':'Disabled'}</small></div><div className="wt-actions">{[x.enabled?'Disable':'Enable','Run',...(x.state==='Running'?['Stop']:[])].map(a=><button key={a} disabled={loading} onClick={()=>action('windows_task_change',{name:x.name,path:x.path,action:a},`${a} scheduled task ${x.name}`,'Tasks can affect system stability. Review the task before proceeding.')}>{a}</button>)}</div></div>)}</>}
  {section==='Disk Cleanup'&&data&&<div className="wt-panel">
    <h3>Disk Cleanup · 8 categories</h3>
    {!data.isAdministrator&&<p className="wt-muted">Standard permissions. For protected locations, close ghost_launcher and reopen it with Run as administrator.</p>}
    <p className="wt-muted">Scans the same eight categories as optimizerDuck. No automatic cleaning. Select files to remove; in-use and inaccessible files are skipped. Windows.old and Recycle Bin can contain personal files.</p>
    <div className="wt-cleanup-summary"><div><b>{cleanupItems.reduce((sum,x)=>sum+x.fileCount,0).toLocaleString()}</b><small>Total files/items</small></div><div><b>{bytesText(cleanupItems.reduce((sum,x)=>sum+x.sizeBytes,0))}</b><small>Total scanned</small></div><div><b>{bytesText(selectedBytes)}</b><small>Selected for cleanup</small></div></div>
    <div className="wt-actions wt-cleanup-toolbar"><button disabled={loading||!selectableCleanup.length} onClick={()=>setCleanupSelected(selectableCleanup.map(x=>x.id))}>Select all</button><button disabled={loading||!cleanupSelected.length} onClick={()=>setCleanupSelected([])}>Deselect all</button><button disabled={loading} onClick={()=>fetchSection('Disk Cleanup')}>Rescan all</button></div>
    {cleanupItems.map(x=><div className="wt-item wt-cleanup-item" key={x.id}>
      <label className="wt-cleanup-check"><input type="checkbox" checked={cleanupSelected.includes(x.id)&&x.available&&x.fileCount>0} disabled={loading||!x.available||x.fileCount<=0} onChange={e=>changeCleanupSelection(x.id,e.target.checked)}/><span><b>{x.name}</b><small>{x.description}</small><small>{x.directory||'Windows Recycle Bin (all drives)'} · {x.fileCount.toLocaleString()} files/items</small>{x.accessDenied>0&&<small className="wt-error-text">Access denied in this location</small>}{x.error&&<small className="wt-error-text">{x.error}</small>}</span></label>
      <div className="wt-cleanup-size"><strong>{bytesText(x.sizeBytes)}</strong><small>{!x.available?'Not found':x.risk==='High'?'High risk':x.risk==='Moderate'?'Moderate risk':'Low risk'}</small></div>
    </div>)}
    <div className="wt-actions wt-cleanup-footer"><span>{selectedCleanup.length} selected · {bytesText(selectedBytes)}</span><button disabled={loading||!selectedCleanup.length} onClick={cleanSelected}>Clean selected</button></div>
    <p className="wt-muted">Deleting files is irreversible. Windows Update cache and system folders may require running as Administrator. Not all scanned bytes will necessarily be freed.</p>
  </div>}
  {section==='Bloatware'&&<><p className="wt-muted">Lists removable AppX packages for the current user. Removing a package may affect Windows features; no automatic removal.</p>{filtered.map((x:any,i:number)=><div className="wt-item" key={i}><div><b>{x.name}</b><small>{x.version} · {x.fullName}</small></div><button disabled={loading} onClick={()=>action('windows_appx_remove',{fullName:x.fullName},`Uninstall ${x.name}`,'This removal is not automatically reversible. Make sure you recognize the package.')}>Uninstall</button></div>)}</>}
  {section==='Backups'&&<div className="wt-panel"><h3>Revert Windows settings</h3><p>Registry changes made from Windows Customize, Gaming and Optimizer are recorded in <code>.cache/revert/tweaks.jsonl</code>.</p><div className="wt-actions"><button disabled={loading} onClick={()=>action('windows_undo_last',{},'Undo the last ghost_launcher registry change','The most recent recorded tweak will be restored.')}>Undo last tweak</button><button disabled={loading} onClick={()=>action('windows_restore_point',{},'Create Windows restore point','This requires administrator privileges and System Protection enabled.')}>Create restore point</button></div><p className="wt-muted">Startup entries have their own Restore button. Task changes and AppX removals are not included in the tweak undo journal. Disk cleanup is irreversible.</p></div>}
  </div></div>
  </div>
}
