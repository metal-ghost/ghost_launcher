import React,{useEffect,useMemo,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import './telemetry.css';

type Sensor={id:string;name:string;type:'Temperature'|'Fan'|'Load';value:number};
type Snapshot={timestamp:number;temperatureSource:string;cpuLoad:number|null;gpuLoad:number|null;cpuTemp:number|null;gpuTemp:number|null;sensors:Sensor[]};
type Series={id:string;name:string;type:'Temperature'|'Fan'|'Load';group:string;unit:string;value:number};
type Preferences=Record<string,{visible:boolean;color:string}>;
type Sample={timestamp:number;values:Record<string,number>};
const STORE='ghost_launcher.telemetry.sensor_preferences.v1';
const PALETTE=['#f59e0b','#f87171','#60a5fa','#34d399','#a78bfa','#f472b6','#22d3ee','#eab308','#fb923c','#4ade80','#c084fc','#38bdf8'];
const LIMIT=90,WIDTH=860,HEIGHT=270,LEFT=54,RIGHT=56,TOP=20,BOTTOM=32;
const plotW=WIDTH-LEFT-RIGHT,plotH=HEIGHT-TOP-BOTTOM;
const n=(x:unknown)=>typeof x==='number'&&Number.isFinite(x)?x:null;
function sensorGroup(s:Sensor){const id=s.id.toLowerCase(),name=s.name.toLowerCase();
 if(/\/gpu\//.test(id))return 'GPU';
 if(/\/cpu\//.test(id))return 'CPU';
 if(/\/hdd\/|\/storage\/|\/nvme\/|\/ssd\/|\/drive\//.test(id)||/ssd|nvme|drive|disk/.test(name))return 'Drives';
 if(/vrm|mosfet|vcore/.test(name))return 'VRM';
 if(/dimm|memory module|ddr\d|ram module/.test(name))return 'DIMM';
 if(/motherboard|mainboard|system|chipset|pch|systin|auxiliary/.test(name)||/\/lpc\//.test(id))return 'Motherboard';
 return 'Other sensors';
}
function readPrefs():Preferences{try{const x=JSON.parse(localStorage.getItem(STORE)||'{}');return x&&typeof x==='object'&&!Array.isArray(x)?x:{};}catch{return {};}}
function seriesFromSnapshot(snapshot:Snapshot):Series[]{
 const native:Series[]=(snapshot.sensors||[]).filter(s=>s&&typeof s.id==='string'&&n(s.value)!==null&&['Temperature','Fan','Load'].includes(s.type)).map(s=>({id:'sensor:'+s.id,name:s.name||s.id,type:s.type,group:sensorGroup(s),unit:s.type==='Fan'?'RPM':s.type==='Load'?'%':'°C',value:s.value}));
 // CPU load works even when no hardware monitoring provider is available.
 if(n(snapshot.cpuLoad)!==null && !native.some(s=>s.type==='Load'&&s.group==='CPU'))native.push({id:'builtin:cpuLoad',name:'CPU Usage',type:'Load',group:'CPU',unit:'%',value:snapshot.cpuLoad!});
 if(n(snapshot.gpuLoad)!==null && !native.some(s=>s.type==='Load'&&s.group==='GPU'))native.push({id:'builtin:gpuLoad',name:'GPU Usage',type:'Load',group:'GPU',unit:'%',value:snapshot.gpuLoad!});
 return native;
}
function chartPath(samples:Sample[],id:string,max:number){let path='';let last=false;
 samples.forEach((s,i)=>{const v=n(s.values[id]);if(v===null){last=false;return;}
  const x=LEFT+(LIMIT<=1?0:i/(LIMIT-1))*plotW,y=TOP+(1-Math.max(0,Math.min(v,max))/max)*plotH;
  path+=`${last?' L':' M'}${x.toFixed(1)} ${y.toFixed(1)}`;last=true;
 });return path.trim();
}
function Graph({samples,series,prefs,kind}:{samples:Sample[];series:Series[];prefs:Preferences;kind:'main'|'fans'}){
 const active=series.filter(s=>(kind==='fans'?s.type==='Fan':s.type!=='Fan')&&prefs[s.id]?.visible);
 const max=kind==='fans'?Math.max(1000,...active.flatMap(s=>samples.map(x=>x.values[s.id]||0))):Math.max(100,...active.filter(s=>s.type==='Temperature').flatMap(s=>samples.map(x=>x.values[s.id]||0)));
 const cap=kind==='fans'?Math.ceil(max/500)*500:Math.ceil(max/20)*20;
 const start=samples[0]?new Date(samples[0].timestamp).toLocaleTimeString():'';
 const end=samples.at(-1)?new Date(samples.at(-1)!.timestamp).toLocaleTimeString():'';
 return <div className="wt-graph-wrap"><svg className="wt-telemetry-chart" viewBox={`0 0 ${WIDTH} ${HEIGHT}`} role="img" aria-label={kind==='fans'?'Fan speed history in RPM':'Temperature in degrees Celsius and utilization in percent'}>
   {[0,25,50,75,100].map(v=>{const y=TOP+(1-v/100)*plotH;return <g key={v}><line x1={LEFT} y1={y} x2={WIDTH-RIGHT} y2={y} stroke="currentColor" opacity=".15"/><text x={LEFT-7} y={y+4} textAnchor="end" fontSize="12" fill="currentColor">{Math.round(cap*v/100)}{kind==='fans'?'':'°'}</text>{kind==='main'&&<text x={WIDTH-RIGHT+8} y={y+4} fontSize="12" fill="currentColor">{v}%</text>}</g>})}
   {active.map(s=><path key={s.id} d={chartPath(samples,s.id,kind==='fans'?cap:s.type==='Temperature'?cap:100)} fill="none" stroke={prefs[s.id]?.color||'#94a3b8'} strokeWidth="2.2" strokeLinejoin="round" strokeLinecap="round"/>)}
   <text x={LEFT} y={HEIGHT-8} fill="currentColor" fontSize="11">{start}</text><text x={WIDTH-RIGHT} y={HEIGHT-8} fill="currentColor" fontSize="11" textAnchor="end">{end}</text>
  </svg>{active.length===0&&<div className="wt-graph-empty">{kind==='fans'?'Select available fans to display RPM.':'Select temperature or utilization sensors above.'}</div>}</div>;
}
export default function TelemetryChart(){
 const [samples,setSamples]=useState<Sample[]>([]),[available,setAvailable]=useState<Series[]>([]),[source,setSource]=useState('Checking…'),[error,setError]=useState(''),[paused,setPaused]=useState(false);
 const [prefs,setPrefs]=useState<Preferences>(readPrefs);
 const [filter,setFilter]=useState('All');
 useEffect(()=>{try{localStorage.setItem(STORE,JSON.stringify(prefs));}catch{}},[prefs]);
 useEffect(()=>{if(paused)return;let alive=true,busy=false;
  const poll=async()=>{if(busy)return;busy=true;try{
    const response=await invoke<Snapshot>('windows_telemetry');if(!alive)return;
    const curr=seriesFromSnapshot(response);
    setSource(String(response.temperatureSource||'Unavailable'));
    setAvailable(old=>{const map=new Map(old.map(s=>[s.id,s]));curr.forEach(s=>map.set(s.id,s));return [...map.values()].sort((a,b)=>a.group.localeCompare(b.group)||a.name.localeCompare(b.name));});
    const data:Record<string,number>={};curr.forEach(s=>{data[s.id]=s.value;});
    setSamples(old=>[...old,{timestamp:Number(response.timestamp)||Date.now(),values:data}].slice(-LIMIT));setError('');
  }catch(e){if(alive)setError(String(e));}finally{busy=false;}};
  void poll();const timer=window.setInterval(poll,4000);return()=>{alive=false;window.clearInterval(timer)};
 },[paused]);
 // Preferences persist across launches; unseen sensors are disabled unless they are CPU/GPU defaults.
 const selected=(s:Series)=>prefs[s.id]?.visible??(s.group==='CPU'||s.group==='GPU');
 const color=(s:Series)=>prefs[s.id]?.color||PALETTE[Math.abs([...s.id].reduce((a,c)=>((a*31+c.charCodeAt(0))|0),7))%PALETTE.length];
 const visiblePrefs=useMemo(()=>Object.fromEntries(available.map(s=>[s.id,{visible:selected(s),color:color(s)}])),[available,prefs]);
 const setSensor=(s:Series,changes:Partial<{visible:boolean;color:string}>)=>setPrefs(old=>({...old,[s.id]:{visible:selected(s),color:color(s),...changes}}));
 const tempAndLoad=available.filter(s=>s.type!=='Fan');const fans=available.filter(s=>s.type==='Fan');
 const groups=['All','CPU','GPU','VRM','DIMM','Motherboard','Drives','Other sensors'];
 const shown=tempAndLoad.filter(s=>filter==='All'||s.group===filter);
 return <div className="wt-panel wt-telemetry">
  <div className="wt-telemetry-head"><div><h3>Live hardware sensors</h3><small>4 s polling · last {LIMIT} samples (~6 min) · readings depend on available hardware sensors</small></div><div className="wt-actions"><button onClick={()=>setPaused(v=>!v)}>{paused?'Resume':'Pause'}</button><button onClick={()=>setSamples([])}>Clear history</button></div></div>
  <div className="wt-telemetry-status"><small>Sensor provider: {source}. Temperature, VRM, DIMM, drives and fan RPM require LibreHardwareMonitor/OpenHardwareMonitor to expose those sensors through WMI. Missing sensors are not estimated.</small>{error&&<small className="wt-error-text">{error}</small>}</div>
  <div className="wt-sensor-section"><div className="wt-sensor-head"><h4>Temperatures & utilization</h4><select aria-label="Filter sensor category" value={filter} onChange={e=>setFilter(e.target.value)}>{groups.map(g=><option key={g} value={g}>{g}</option>)}</select></div>
    <div className="wt-sensor-list">{shown.length?shown.map(s=><div className="wt-sensor-row" key={s.id} title={s.id}><label><input type="checkbox" checked={selected(s)} onChange={e=>setSensor(s,{visible:e.target.checked})}/><span className="wt-sensor-name">{s.group} · {s.name}</span></label><span className="wt-sensor-value">{Number.isFinite(s.value)?s.value.toFixed(1):'N/A'} {s.unit}</span><input aria-label={`Color for ${s.name}`} title={`Line color: ${s.name}`} type="color" value={color(s)} onChange={e=>setSensor(s,{color:e.target.value})}/></div>):<small>No readings available for this category.</small>}</div>
    <Graph samples={samples} series={available} prefs={visiblePrefs} kind="main"/>
  </div>
  <div className="wt-sensor-section"><div className="wt-sensor-head"><h4>Fan speed — separate RPM graph</h4><small>{fans.length} available fan sensor(s)</small></div>
    <div className="wt-sensor-list">{fans.length?fans.map(s=><div className="wt-sensor-row" key={s.id} title={s.id}><label><input type="checkbox" checked={selected(s)} onChange={e=>setSensor(s,{visible:e.target.checked})}/><span className="wt-sensor-name">{s.group} · {s.name}</span></label><span className="wt-sensor-value">{s.value.toFixed(0)} RPM</span><input aria-label={`Color for ${s.name}`} type="color" value={color(s)} onChange={e=>setSensor(s,{color:e.target.value})}/></div>):<small>No fan RPM sensors detected. Enable WMI sensors in LibreHardwareMonitor or OpenHardwareMonitor if supported.</small>}</div>
    <Graph samples={samples} series={available} prefs={visiblePrefs} kind="fans"/>
  </div>
 </div>;
}
