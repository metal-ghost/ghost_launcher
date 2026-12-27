import {Window} from 'happy-dom';
import {build} from 'esbuild';
import assert from 'node:assert/strict';
import vm from 'node:vm';
const result=await build({entryPoints:['src/main.tsx'],bundle:true,write:false,format:'iife',loader:{'.css':'empty','.png':'dataurl'},define:{'process.env.NODE_ENV':'"production"'}});
const window=new Window({url:'http://localhost:1420',settings:{disableJavaScriptEvaluation:false}});
globalThis.window=window;globalThis.document=window.document;
Object.defineProperty(globalThis,'navigator',{value:window.navigator,configurable:true});
globalThis.HTMLElement=window.HTMLElement;globalThis.Event=window.Event;globalThis.MouseEvent=window.MouseEvent;
globalThis.getComputedStyle=window.getComputedStyle.bind(window);
const labelObservers=new Map();
globalThis.ResizeObserver=class {
 constructor(callback){this.callback=callback}
 observe(target){this.target=target;labelObservers.set(target,this.callback)}
 disconnect(){labelObservers.delete(this.target)}
};
const canvasDraws=[];
window.HTMLCanvasElement.prototype.getContext=function(){
 return {drawImage(...args){canvasDraws.push({args,quality:this.imageSmoothingQuality})}};
};
const callbacks=new Map(),listeners=new Map();let id=1,state={profile:'Default',profiles:{Default:[{name:'App One',path:'a.exe',category:'General',url:'https://apps.example.com'},{name:'App Two',path:'b.exe',category:'General'},{name:'Game One',path:'g.exe',category:'Games',gameCategory:'Action'}],Other:[{name:'Other App',path:'a.exe',category:'General'},{name:'Duplicate Path',path:'a.exe',category:'General'}]}},launched='';
const refreshedIcons=[];
let allowDelete=false;
let cleanupEmpty=false;
window.confirm=()=>allowDelete;
window.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback:fn=>{callbacks.set(id,fn);return id++},unregisterCallback:i=>callbacks.delete(i),invoke:async(cmd,args)=>{
 if(cmd==='control_top_bar'){launched=args.action;return}
 if(cmd==='load')return state;
 if(cmd==='save'){state=JSON.parse(JSON.stringify(args.data));return}
 if(cmd==='icon'){
  if(args.refresh)refreshedIcons.push({path:args.path,custom:args.custom});
  return args.path==='a.exe'?'data:image/png;base64,AAAA':'';
 }
 if(cmd==='pick')return 'shared.png';
 if(cmd==='cache_image')return args.kind==='background'?'.\\.cache\\backgrounds\\shared.png':'.\\.cache\\covers\\shared.png';
 if(cmd==='dock_window'){launched=args.edge;return}
 if(cmd==='cover_image')return '';
 if(cmd==='launch'){launched=args.path;return}
 if(cmd==='website_metadata')return {title:'Example Website',favicon:'data:image/png;base64,AAAA'};
 if(cmd==='website_favicon')return 'data:image/png;base64,AAAA';
 if(cmd==='website'){launched=args.url;return}
 if(cmd==='prepare_dropped')return [{name:'Imported App',path:'imported.exe',category:'General'}];
 if(cmd==='scan_windows_apps')return [
  {name:'Existing entry',path:'A.EXE',category:'General'},
  {name:'Calculator',path:'shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App',category:'General'},
  {name:'Desktop shortcut',path:'C:\\Start\\Desktop.lnk',category:'General'},
  {name:'Duplicate shortcut',path:'c:/Start/Desktop.lnk',category:'General'}
 ];
 if(cmd==='plugin:event|listen'){listeners.set(args.event,args.handler);return args.handler}
 if(cmd==='windows_dashboard')return {CPU:[{Model:'Mock CPU',Cores:8}],Security:[{'Secure Boot':null}]};
 if(cmd==='windows_cleanup')return {
  preview:args.preview,
  isAdministrator:false,
  categories:[{id:'TempFiles',name:'User temporary files',directory:'Temp',risk:'Low',available:true,
   sizeBytes:0,fileCount:cleanupEmpty&&!args.preview?0:1,cleaned:!args.preview,removed:0,
   failed:cleanupEmpty?0:1,accessDenied:cleanupEmpty?0:1,inUse:0,error:''}]
 };
 return null;
}};
window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener(){}};
document.body.innerHTML='<div id="root"></div>';
const tick=()=>new Promise(r=>setTimeout(r,50));
const q=s=>{const el=document.querySelector(s);assert.ok(el,s);return el};
const button=(t)=>{const el=[...document.querySelectorAll('button')].find(b=>b.textContent.trim()===t);assert.ok(el,t);return el};
const click=async(el)=>{el.click();await tick()};
const ctx=async(el)=>{el.dispatchEvent(new window.MouseEvent('contextmenu',{bubbles:true,button:2,clientX:100,clientY:100}));await tick()};
const select=async(el,v)=>{el.value=v;el.dispatchEvent(new window.Event('change',{bubbles:true}));await tick()};
vm.runInThisContext(result.outputFiles[0].text);
await tick();await tick();
assert.ok(document.body.textContent.includes('App One'));
const originalIcon=q('[data-app-path="a.exe"] .resampled-icon img');
const resampledIcon=q('[data-app-path="a.exe"] .resampled-icon canvas');
let iconSize=96;
Object.defineProperties(originalIcon,{
 complete:{value:true},
 naturalWidth:{value:256},
 naturalHeight:{value:128},
 clientWidth:{get:()=>iconSize},
 clientHeight:{get:()=>iconSize}
});
Object.defineProperty(window,'devicePixelRatio',{value:2});
originalIcon.dispatchEvent(new window.Event('load'));
assert.equal(resampledIcon.width,192);
assert.deepEqual(canvasDraws.at(-1),{args:[originalIcon,0,48,192,96],quality:'high'});
iconSize=128;
labelObservers.get(originalIcon)();
assert.equal(resampledIcon.width,256);
assert.deepEqual(canvasDraws.at(-1),{args:[originalIcon,0,64,256,128],quality:'high'});
const scaledLabel=q('[data-app-path="a.exe"] .card-label');
scaledLabel.parentElement.style.fontSize='12px';
let labelWidth=50;
let letters=0;
Object.defineProperties(scaledLabel,{
 clientWidth:{get:()=>labelWidth},
 scrollWidth:{get:()=>Number.parseFloat(scaledLabel.style.fontSize||'12')*5},
 scrollHeight:{get:()=>Math.ceil(letters * Number.parseFloat(scaledLabel.style.fontSize||'12') / labelWidth) * 1.25 * Number.parseFloat(scaledLabel.style.fontSize||'12')}
});
const resizeLabel=labelObservers.get(scaledLabel.parentElement);
resizeLabel([{contentRect:{width:labelWidth}}]);
assert.equal(scaledLabel.style.fontSize,'10px');
labelWidth=100;
resizeLabel([{contentRect:{width:labelWidth}}]);
assert.equal(scaledLabel.style.fontSize,'');
letters=40;
resizeLabel([{contentRect:{width:99}}]);
assert.equal(scaledLabel.style.fontSize,'5px');
assert.equal(scaledLabel.dataset.autoScale,'true');
await click(q('article[data-app-path="a.exe"] .appicon'));assert.equal(launched,'a.exe');
const websiteOverlay=q('article[data-app-path="a.exe"] .card-media > .official-website-overlay');
assert.equal(websiteOverlay.dataset.shortcutStyle,'Hidden');
assert.ok(websiteOverlay.parentElement.querySelector(':scope > .appicon'));
assert.equal(document.querySelector('article[data-app-path="a.exe"] .name button'),null);
await click(websiteOverlay);assert.equal(launched,'https://apps.example.com');
await ctx(q('article[data-app-path="a.exe"]'));await click(button('Change Background Color'));await click(q('button[aria-label="#253047"]'));await click(button('Save'));
assert.equal(state.profiles.Default[0].backgroundColor.color,'#253047');
await click([...document.querySelectorAll('.categories button')].find(b=>b.textContent.includes('General')));
await ctx(q('main'));await click(button('Change Background'));await click(q('button[aria-label="#234e36"]'));await click(button('Choose image'));await click(button('Save'));
assert.equal(state.categories.find(x=>x.name==='General').background.color,'#234e36');
assert.equal(state.categories.find(x=>x.name==='General').background.image,'.\\.cache\\backgrounds\\shared.png');
const drag=async()=>{
 const source=q('article[data-app-path="a.exe"] .appicon'),target=q('article[data-app-path="b.exe"]');
 source.setPointerCapture=()=>{};source.hasPointerCapture=()=>false;
 document.elementFromPoint=()=>target;
 for(const [type,x] of [['pointerdown',10],['pointermove',100],['pointerup',100]]){
  source.dispatchEvent(new window.PointerEvent(type,{bubbles:true,button:0,pointerId:1,clientX:x,clientY:20}));await tick();
 }
};
await drag();assert.equal(state.profiles.Default[0].path,'a.exe');
await click(q('.nav-menu summary'));
await select(q('.nav-menu-group[aria-label="View"] select[aria-label="Sort"]'),'Manual');
await click(q('.nav-menu summary'));
await drag();assert.equal(state.profiles.Default[0].path,'b.exe');
const appIcon=q('article[data-app-path="a.exe"] .appicon');
launched='';
appIcon.dispatchEvent(new window.MouseEvent('click',{bubbles:true,detail:1}));
await tick();assert.equal(launched,'');
for(const type of ['pointerdown','pointerup']){
 appIcon.dispatchEvent(new window.PointerEvent(type,{bubbles:true,button:0,pointerId:1}));
}
appIcon.dispatchEvent(new window.MouseEvent('click',{bubbles:true,detail:1}));
await tick();assert.equal(launched,'a.exe');
callbacks.get(listeners.get('tauri://drag-drop'))({payload:{paths:['imported.exe'],position:{x:10,y:10}}});await tick();
await click(button('Import selected (1)'));
assert.ok(state.profiles.Default.some(a=>a.path==='imported.exe'));
assert.equal(document.querySelectorAll('.top-controls select').length,0);
assert.deepEqual([...document.querySelectorAll('.primary-tabs button')].map(b=>b.textContent.trim()),['Library','Games','Websites','Windows Tools']);
assert.equal(document.querySelectorAll('.window-controls button').length,3);
assert.ok(q('.heading input[aria-label="Search"]'));
assert.equal(document.querySelectorAll('.library-controls select').length,0);
assert.equal(document.querySelectorAll('article .cardtools').length,0);
assert.ok(q('nav.mainnav .categories'));
const menu=async name=>{if(!q('.nav-menu').open)await click(q('.nav-menu summary'));const action=button(name);await click(action)};
assert.equal(document.querySelector('.nav-right > select'),null);
assert.deepEqual([...document.querySelectorAll('.nav-menu-group > h2')].map(group=>group.textContent),[
 'File','Edit','View','Settings'
]);
await menu('Manage categories');assert.ok(q('.category-editor'));
assert.equal(q('.nav-menu').open,false);
await menu('Settings');await click(button('Layout'));
const setting=label=>[...document.querySelectorAll('label.settingrow')].find(x=>x.querySelector('span')?.textContent===label).querySelector('select');
await select(setting('Library view'),'Detailed');
await select(setting('Icon size'),'96');
await select(setting('Official website shortcut style'),'Transparent');
assert.equal(state.websiteShortcutStyle,'Transparent');
await click(button('Library'));
assert.equal(q('article[data-app-path="a.exe"] .official-website-overlay').dataset.shortcutStyle,'Transparent');
await menu('Settings');
await click(button('Layout'));
await select(setting('Official website shortcut style'),'Overlay');
assert.equal(state.websiteShortcutStyle,'Overlay');
await click(button('Appearance'));await select(setting('Icon / cover text effect'),'Emboss');
assert.equal(state.labelEffect,'Emboss');
await click(q('.nav-menu summary'));await select(q('.nav-menu-items select[aria-label="Theme"]'),'OLED Black');await click(document.querySelector('.nav-menu summary')); 
await click(button('Games'));assert.equal(state.gamesView,'Cover');
await click([...document.querySelectorAll('.categories button')].find(b=>b.textContent.includes('Action')));
await ctx(q('main'));await click(button('Change Background'));await click(q('button[aria-label="#184e77"]'));await click(button('Save'));
assert.equal(state.gameCategories.find(x=>x.name==='Action').background.color,'#184e77');
assert.equal(state.libraryView,'Detailed');assert.equal(state.gamesView,'Cover');assert.equal(state.size,96);assert.equal(state.theme,'OLED Black');
await menu('Settings');await click(button('General'));
await click(button('Dock right'));assert.equal(launched,'right');
await click([...document.querySelectorAll('label.settingrow')].find(x=>x.textContent.includes('Close to Tray')).querySelector('input'));
assert.equal(state.closeToTray,true);
callbacks.get(listeners.get('tray-action'))({payload:'Games'});await tick();assert.ok(document.body.textContent.includes('Game One'));
await click(button('Windows Tools'));await tick();assert.ok(document.body.textContent.includes('Mock CPU'));assert.ok(document.body.textContent.includes('System Information'));
await click(button('Disk Cleanup'));
const cleanupCheckbox=q('.wt-cleanup-check input');
assert.equal(cleanupCheckbox.disabled,false);
await click(cleanupCheckbox);
allowDelete=true;
await click(button('Clean selected'));
allowDelete=false;
assert.ok(q('.wt-info').textContent.includes('Access denied: 1'));
assert.ok(q('.wt-info').textContent.includes('Run as administrator'));
cleanupEmpty=true;
await click(q('.wt-cleanup-check input'));
allowDelete=true;
await click(button('Clean selected'));
allowDelete=false;
assert.ok(q('.wt-info').textContent.includes('no eligible items remained'));
await click(button('Websites'));
assert.ok(q('.nav-menu summary'));
await click(q('.nav-menu summary'));
await click(button('＋ Add Website'));
const urlField=q('.editor input[type=url]');
Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(urlField,'https://example.com');urlField.dispatchEvent(new window.Event('input',{bubbles:true}));urlField.dispatchEvent(new window.Event('change',{bubbles:true}));
await tick();
await click(button('Save website'));await tick();
assert.equal(state.websites.length,1);
assert.equal(state.websites[0].name,'Example Website');
assert.ok(q('article.websitecard'));
await click(q('article.websitecard .appicon'));assert.equal(launched,'https://example.com');
await ctx(q('article.websitecard'));
await click(button('Background Color'));
await click(q('button[aria-label="#253047"]'));
await click(button('Save'));
assert.equal(state.websites[0].backgroundColor.color,'#253047');
await click(q('.nav-menu summary'));
await select(q('.nav-menu-items select[aria-label="Card Style"]'),'Neon');
assert.equal(state.cardStylePreset,'Neon');
assert.equal(document.documentElement.getAttribute('data-card-style'),'Neon');
assert.equal(document.querySelectorAll('.library-controls button').length,0);
await menu('Settings');await click(button('Appearance'));
const autoScale=[...document.querySelectorAll('label.settingrow')]
 .find(row=>row.querySelector('span')?.textContent==='Auto-scale icon / cover labels')
 .querySelector('input');
assert.equal(autoScale.checked,true);
await click(autoScale);assert.equal(state.labelAutoScale,false);
await select(setting('Icon / cover label style'),'Border');
assert.equal(state.labelStyle,'Border');
await click(button('Websites'));assert.equal(q('.websitecard .card-label').dataset.labelStyle,'Border');
await menu('Settings');await click(button('Appearance'));
await select(setting('Icon / cover label style'),'Line above');
await click(button('Library'));assert.equal(q('[data-app-path="a.exe"] .card-label').dataset.labelStyle,'Line above');
await menu('Settings');await click(button('Appearance'));
await select(setting('Icon / cover label style'),'Hidden');
await click(button('Games'));assert.equal(document.querySelector('.card-label'),null);
assert.equal(q('[data-app-path="g.exe"] button[aria-label="Game One"]').getAttribute('aria-label'),'Game One');
await click(button('Library'));
assert.ok(q('article[data-app-path="a.exe"] .official-website-overlay'));
await menu('Edit entries in bulk');assert.ok(q('.batch-editor'));
const batchChoice=text=>[...document.querySelectorAll('.batch-editor label')]
 .find(label=>label.firstChild?.textContent.trim()===text)?.querySelector('select');
const chooseBatchEntry=name=>[...document.querySelectorAll('.batch-editor li label')]
 .find(label=>label.querySelector('strong')?.textContent===name).querySelector('input');
await click(chooseBatchEntry('App One'));
await click(chooseBatchEntry('App Two'));
await select(batchChoice('Move to category'),'Games');
await select(batchChoice('Game category'),'Action');
await click(button('Choose shared icon'));
await click(button('Apply changes'));
const moved=state.profiles.Default.filter(entry=>['a.exe','b.exe'].includes(entry.path));
assert.deepEqual(moved.map(entry=>[entry.category,entry.gameCategory,entry.icon]),[
 ['Games','Action','shared.png'],['Games','Action','shared.png']
]);
assert.equal(state.profiles.Other[0].category,'General');
assert.deepEqual(refreshedIcons.slice(-2).map(entry=>entry.custom),['shared.png','shared.png']);
await click(button('Use original icons'));
await click(button('Apply changes'));
assert.ok(state.profiles.Default.filter(entry=>['a.exe','b.exe'].includes(entry.path)).every(entry=>entry.icon===''));
await click(button('Delete selected entries'));
assert.equal(state.profiles.Default.length,4);
allowDelete=true;
await click(button('Delete selected entries'));
assert.deepEqual(state.profiles.Default.map(entry=>entry.path).sort(),['g.exe','imported.exe']);
await select(batchChoice('Items'),'Websites');
await click(button('Select all matching'));
await select(batchChoice('Move to category'),'News');
await click(button('Apply changes'));
assert.equal(state.websites[0].category,'News');
assert.equal(state.profiles.Other[0].path,'a.exe');
await click(button('Profiles & maintenance'));
await select(q('.settingrow select'),'Other');
assert.equal(state.profile,'Other');
await click(button('Batch editor'));
await click(chooseBatchEntry('Other App'));
assert.equal(chooseBatchEntry('Duplicate Path').checked,false);
assert.ok(document.querySelector('.batch-editor').textContent.includes('1 selected'));
await select(batchChoice('Move to category'),'Tools');
await click(button('Apply changes'));
assert.deepEqual(state.profiles.Other.map(entry=>entry.category),['Tools','General']);
await click(button('Delete selected entries'));
assert.deepEqual(state.profiles.Other.map(entry=>entry.name),['Duplicate Path']);
await menu('Scan');
await click(button('Scan Windows installed apps'));
const scanResults=[...document.querySelectorAll('.result')];
assert.deepEqual(scanResults.map(row=>row.querySelector('span').textContent),['Calculator','Desktop shortcut']);
assert.ok(scanResults.every(row=>!row.querySelector('input[type=checkbox]').checked));
await click(scanResults[0].querySelector('input[type=checkbox]'));
await click(button('Import selected (1)'));
assert.equal(state.profiles.Other[1].name,'Calculator');
assert.equal(state.profiles.Other[1].path,'shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App');
assert.ok(!state.profiles.Other.some(entry=>entry.name==='Desktop shortcut'));
const categoryButton=name=>[...document.querySelectorAll('.categories button')]
 .find(item=>item.textContent.trim().endsWith(name));
await click(categoryButton('Tools'));
await click(button('Games'));await click(categoryButton('Action'));
await click(button('Websites'));await click(categoryButton('News'));
assert.deepEqual([state.lastLibraryCategory,state.lastGameCategory,state.lastWebsiteCategory],['Tools','Action','News']);
document.body.innerHTML='<div id="root"></div>';
vm.runInThisContext(result.outputFiles[0].text);
await tick();await tick();
assert.equal(categoryButton('Tools').getAttribute('aria-pressed'),'true');
await click(button('Games'));assert.equal(categoryButton('Action').getAttribute('aria-pressed'),'true');
await click(button('Websites'));assert.equal(categoryButton('News').getAttribute('aria-pressed'),'true');
console.log('PASS batch editor: category and icon changes, profile isolation, confirmed deletion and website edits');
console.log('PASS mock DOM: launcher actions, backgrounds, manual reorder, Explorer import, website add/open/background, card presets, display controls, theme, tray and system dashboard');


await click(button('Floating Top Bar'));
assert.equal(launched, 'open');

globalThis.isTauri = true;
window.__TAURI_INTERNALS__.metadata.currentWindow.label = 'top-bar';
document.body.innerHTML = '<div id="root"></div>';
vm.runInThisContext(result.outputFiles[0].text);
await tick();
assert.ok(q('.floating-top-bar'));
for (const tab of ['Library', 'Games', 'Websites', 'Windows Tools']) {
  await click(button(tab));
  assert.equal(launched, tab);
}
await click(q('[aria-label="Collapse launcher"]'));
assert.equal(launched, 'collapse');
await click(q('[aria-label="Return to window"]'));
assert.equal(launched, 'close');
console.log('PASS mock DOM: floating top bar entry point, tabs and controls');
await window.happyDOM.close();
