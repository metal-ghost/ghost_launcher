import type {CSSProperties} from 'react';
export function labelEffect(mode:string,intensity:number):CSSProperties{
 const n=Math.min(5,Math.max(0,Number(intensity)||0));
 if(!n||mode==='Normal')return {textShadow:'none'};
 const dark='rgba(0,0,0,.82)',light='rgba(255,255,255,.75)';
 switch(mode){
 case 'Emboss':return {textShadow:`-${n}px -${n}px 0 ${light}, ${n}px ${n}px 0 ${dark}`};
 case 'Relief':return {textShadow:`-${n}px -${n}px 0 ${dark}, ${n}px ${n}px 0 ${light}`};
 case 'Shadow':return {textShadow:`${n}px ${n}px ${n*2}px ${dark}`};
 case 'Outline':return {textShadow:`-${n}px 0 ${dark}, ${n}px 0 ${dark}, 0 -${n}px ${dark}, 0 ${n}px ${dark}`};
 case 'Glow':return {textShadow:`0 0 ${n*3}px var(--accent), 0 0 ${n}px var(--accent)`};
 default:return {textShadow:'none'};
 }
}
