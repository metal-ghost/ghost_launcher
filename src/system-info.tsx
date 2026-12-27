import React from 'react';
import {invoke} from '@tauri-apps/api/core';
const groups=['CPU','GPU / Display','RAM','Motherboard / BIOS','Storage devices','Storage volumes','Windows','Network','Security'];
const display=(v:any)=>v===null||v===undefined||v===''?'N/A':typeof v==='boolean'?(v?'Yes':'No'):String(v);
export default function SystemInfo({data,onError,onInfo}:any){
 const text=groups.map(g=>g+'\n'+(data[g]?.length?data[g].map((r:any)=>Object.entries(r).map(([k,v])=>k+': '+display(v)).join('\n')).join('\n\n'):'N/A')).join('\n\n');
 const copy=async()=>{try{
  if(navigator.clipboard?.writeText){await navigator.clipboard.writeText(text);}
  else{const field=document.createElement('textarea');field.value=text;field.style.position='fixed';field.style.opacity='0';document.body.append(field);field.select();const copied=document.execCommand('copy');field.remove();if(!copied)throw new Error('Clipboard unavailable');}
  onInfo('System details copied.');
 }catch(e){onError(String(e))}};
 const exportReport=async(format:string)=>{try{const saved=await invoke('export_system_report',{format,content:format==='json'?JSON.stringify(data,null,2):text});if(saved)onInfo('System report exported.')}catch(e){onError(String(e))}};
 return <div className="system-info"><div className="system-info-toolbar"><div><h3>System Information</h3><small>Windows hardware and configuration · snapshot only</small></div><div className="line"><button onClick={copy}>Copy Details</button><button onClick={()=>exportReport('txt')}>Export TXT</button><button onClick={()=>exportReport('json')}>Export JSON</button></div></div>
 <div className="system-info-grid">{groups.map(g=><section className="system-info-card" key={g}><h3>{g}</h3>{data[g]?.length?data[g].map((row:any,i:number)=><dl key={i}>{Object.entries(row).map(([k,v])=><React.Fragment key={k}><dt>{k}</dt><dd>{display(v)}</dd></React.Fragment>)}</dl>):<p>N/A</p>}</section>)}</div></div>
}
