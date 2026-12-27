import React,{useState} from 'react';
const presets=['#000000','#ffffff','#253047','#34495e','#752828','#234e36','#184e77','#754c9c','#f0b24e'];
const alpha=(v:any)=>Math.min(1,Math.max(0,Number(v?.opacity??100)/100));
export function cardStyle(v:any):React.CSSProperties{
 if(!v?.color||!/^#[0-9a-f]{6}$/i.test(v.color))return {};
 return {backgroundColor:v.color+Math.round(alpha(v)*255).toString(16).padStart(2,'0')};
}
export function backgroundStyle(v:any,image:string):React.CSSProperties{
 const sizes:Record<string,string>={Fill:'cover',Fit:'contain',Stretch:'100% 100%',Center:'auto',Tile:'auto'};
 return {backgroundColor:v.color||'transparent',backgroundImage:image?`url("${image}")`:undefined,backgroundSize:sizes[v.mode]||'cover',backgroundPosition:'center',backgroundRepeat:v.mode==='Tile'?'repeat':'no-repeat',opacity:alpha(v)};
}
export function BackgroundEditor({card,initial,choose,save,cancel}:any){
 const [value,setValue]=useState({color:'#000000',opacity:100,image:'',mode:'Fill',...initial});
 const [error,setError]=useState('');
 const [saving,setSaving]=useState(false);
 const change=(p:any)=>setValue((v:any)=>({...v,...p}));
 const submit=async(next:any)=>{
  setSaving(true);setError('');
  try{await save(next)}catch(e){setError(String(e))}finally{setSaving(false)}
 };
 return <div className="overlay background-dialog" role="dialog" aria-modal="true"><section className="editor">
 <h2>{card?'Change Background Color':'Change Background'}</h2>
 <label>Color<input type="color" value={value.color} onChange={e=>change({color:e.target.value})}/></label>
 <div className="background-swatches">{presets.map(c=><button key={c} title={c} aria-label={c} style={{background:c}} onClick={()=>change({color:c})}/>)}</div>
 {!card&&<><label>Image path<input value={value.image} onChange={e=>change({image:e.target.value})}/></label><div className="line"><button onClick={async()=>{try{const p=await choose();if(p)change({image:p})}catch(e){setError(String(e))}}}>Choose image</button><button onClick={()=>change({image:''})}>Clear image</button></div><label>Image mode<select value={value.mode} onChange={e=>change({mode:e.target.value})}>{['Fill','Fit','Stretch','Center','Tile'].map(m=><option key={m}>{m}</option>)}</select></label></>}
 <label>Opacity · {value.opacity}%<input type="range" min="0" max="100" value={value.opacity} onChange={e=>change({opacity:+e.target.value})}/></label>
 {error&&<p>{error}</p>}
 <div className="line"><button disabled={saving} onClick={()=>submit(card?{color:value.color,opacity:value.opacity}:value)}>Save</button><button disabled={saving} onClick={()=>submit(null)}>{card?'Reset to Default':'Reset Background'}</button><button disabled={saving} onClick={cancel}>Cancel</button></div></section></div>;
}
