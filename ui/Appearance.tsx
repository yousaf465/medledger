import {useState} from 'react';
export const fontNames=['Segoe UI','Arial','Calibri','Verdana','Tahoma','Georgia','Courier New'];
export function applyAppearance(value:any){
 const theme=['light','dark','black','system'].includes(value?.theme)?value.theme:'light';
 const font=fontNames.includes(value?.font)?value.font:'Segoe UI';
 document.documentElement.dataset.theme=theme;
 document.documentElement.dataset.font=font;
 const size=[85,100,115,130,150].includes(value?.size)?value.size:100;
 document.documentElement.dataset.size=String(size);
 document.documentElement.style.setProperty('--font-scale',String(size/100));
 const fallback=font==='Georgia'?'serif':font==='Courier New'?'monospace':'sans-serif';
 document.documentElement.style.setProperty('--app-font',`"${font}", ${fallback}`);
}
export default function Appearance(){
 const [value,V]=useState({theme:document.documentElement.dataset.theme||'light',font:document.documentElement.dataset.font||'Segoe UI',size:Number(document.documentElement.dataset.size)||100}),[busy,B]=useState(false),[message,M]=useState('');
 async function change(next:typeof value){B(true);M('');try{const result=await (window as any).clinic.appearanceSave(next);if(result.error)throw Error(result.error);V(result);applyAppearance(result);M('Appearance saved on this device.');}catch(e:any){M(e.message)}finally{B(false)}}
 return <section className="appearance"><h2>Appearance</h2><p className="muted">Choose your theme and font. Changes apply immediately and are saved on this device, separately from other devices.</p><div className="formgrid"><label>Theme<select value={value.theme} disabled={busy} onChange={e=>change({...value,theme:e.target.value})}><option value="light">Light</option><option value="dark">Dark</option><option value="black">Black (OLED)</option><option value="system">Follow system</option></select></label><label>App font<select value={value.font} disabled={busy} onChange={e=>change({...value,font:e.target.value})}>{fontNames.map(font=><option key={font}>{font}</option>)}</select></label><label>Font size<select value={value.size} disabled={busy} onChange={e=>change({...value,size:Number(e.target.value)})}>{[85,100,115,130,150].map(size=><option key={size} value={size}>{size}%{size===100?' (default)':''}</option>)}</select></label></div><div className="fontpreview"><strong>Medicine inventory & dispensing</strong><p>Employee: Ayesha Khan · Clock ID: 00127</p><p>Stock: 250 tablets · Batch: RS-204</p><small>Aa Bb Cc · 0123456789</small></div><p className="muted">Fonts use those installed on this PC, with a standard fallback. Thermal slips keep black text on white paper and their fixed-width print font.</p><p role="status" aria-live="polite">{message}</p><hr/></section>;
}
