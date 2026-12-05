import {useEffect,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {open} from '@tauri-apps/plugin-dialog';
import {FolderOpen,ImagePlus,X} from 'lucide-react';
import {imageError,type ImageReference,type IpAdapter} from './image-api';
import {displayPath} from './helpers';

export default function IpAdapterControls({value,onChange,de,disabled,fixedMode}:{fixedMode?:IpAdapter['mode'];value:IpAdapter|null;onChange:(value:IpAdapter|null)=>void;de:boolean;disabled:boolean}){
 const [image,setImage]=useState<ImageReference|null>(value?.image??null),[preview,setPreview]=useState('');
 const [model,setModel]=useState(value?.model.path??''),[vision,setVision]=useState(value?.vision.path??'');
 const [weight,setWeight]=useState(value?.weight??0.6),[start,setStart]=useState(value?.start??0),[end,setEnd]=useState(value?.end??1),[mode,setMode]=useState<IpAdapter['mode']>(value?.mode??'linear');
 const [busy,setBusy]=useState(false),[error,setError]=useState('');
 useEffect(()=>{if(value){setImage(value.image);setModel(value.model.path);setVision(value.vision.path);setWeight(value.weight);setStart(value.start);setEnd(value.end);setMode(value.mode);}},[value]);
 useEffect(()=>{let live=true;setPreview('');if(image)void invoke<{preview:string}>('image_reference',{path:image.path}).then(r=>{if(live)setPreview(r.preview);}).catch(()=>{});return()=>{live=false;};},[image?.path,image?.sha256]);
 async function choose(kind:'model'|'vision'|'image'){
  setBusy(true);setError('');try{
   const path=await open({multiple:false,filters:[kind==='image'?{name:'Images',extensions:['png','jpg','jpeg','webp','bmp']}:{name:'Safetensors',extensions:['safetensors']}]});
   if(typeof path!=='string')return;
   if(kind==='image'){const result=await invoke<{reference:ImageReference;preview:string}>('image_edit_source',{path});setImage(result.reference);setPreview(result.preview);}
   else if(kind==='model')setModel(path);else setVision(path);
  }catch(e){setError(imageError(e,de));}finally{setBusy(false);}
 }
 const valid=!!image&&/\.safetensors$/i.test(model)&&/\.safetensors$/i.test(vision)&&Number.isFinite(weight)&&weight>=0&&weight<=2&&Number.isFinite(start)&&Number.isFinite(end)&&start>=0&&start<end&&end<=1;
 return <details className="image-control-details ip-adapter-controls"><summary>IP-Adapter{value?(de?' · aktiv':' · active'):''}</summary>
  <p className="hub-hint">{de?'Ein Bild als Vorlage für Motiv, Stil oder Komposition. Benötigt SDXL, ComfyUI_IPAdapter_plus und zueinander passende SDXL-IP-Adapter-/CLIP-Vision-Modelle als Safetensors. Kein FaceID.':'Use an image to guide subject, style or composition. Requires SDXL, ComfyUI_IPAdapter_plus and matching SDXL IP-Adapter / CLIP Vision safetensors. No FaceID.'}</p>
  <fieldset disabled={disabled||busy}>
   <button type="button" className="button secondary" onClick={()=>void choose('image')}><ImagePlus size={16}/>{de?'IP-Referenzbild wählen':'Choose IP reference image'}</button>
   {image&&<><p className="download-path">{displayPath(image.path).split(/[\\/]/).pop()} · {image.width} × {image.height}</p>{preview&&<img className="ip-adapter-preview" src={preview} alt={de?'IP-Adapter-Vorlage':'IP-Adapter reference'}/>}<p className="hub-hint">{de?'Die Ausgabegröße bleibt frei wählbar. Das Bild dient als Orientierung, nicht als Img2Img-Startbild.':'Output size stays independent. The image provides guidance, not an img2img starting latent.'}</p></>}
   {(['model','vision'] as const).map(kind=><label className="field-label" key={kind}>{kind==='model'?'IP-Adapter · SDXL':'CLIP Vision'}<div className="image-model-path"><input aria-label={kind==='model'?'IP-Adapter model':'IP-Adapter CLIP Vision'} spellCheck={false} value={kind==='model'?model:vision} onChange={e=>kind==='model'?setModel(e.target.value):setVision(e.target.value)} placeholder={kind==='model'?'ip-adapter-plus_sdxl_vit-h.safetensors':'CLIP-ViT-H-14.safetensors'}/><button type="button" className="button secondary" aria-label={kind==='model'?'Choose IP-Adapter model':'Choose IP-Adapter CLIP Vision'} onClick={()=>void choose(kind)}><FolderOpen size={16}/></button></div></label>)}
   <label className="field-label">{de?'Einfluss':'Influence'}<select aria-label="IP-Adapter mode" disabled={!!fixedMode} value={fixedMode??mode} onChange={e=>setMode(e.target.value as IpAdapter['mode'])}><option value="linear">{de?'Motiv und Stil':'Subject and style'}</option><option value="style transfer">{de?'Stil':'Style'}</option><option value="composition">{de?'Komposition':'Composition'}</option></select></label>
   <div className="image-parameters">{([{name:'Weight',label:de?'Stärke':'Weight',value:weight,set:setWeight,max:2},{name:'Start',label:de?'Start':'Start',value:start,set:setStart,max:1},{name:'End',label:de?'Ende':'End',value:end,set:setEnd,max:1}]).map(field=><label className="field-label" key={field.name}>{field.label}<input aria-label={'IP-Adapter '+field.name} type="number" min={0} max={field.max} step={0.05} value={field.value} onChange={e=>field.set(Number(e.target.value))}/></label>)}</div>
   <p className="hub-hint">{de?'Start/Ende geben den Anteil des Samplingverlaufs an (0–1). Mit 0,6 Stärke und 0–1 beginnen. Die Dateien werden nur lokal verwendet.':'Start/end select the sampling interval (0–1). Start with weight 0.6 and interval 0–1. Files stay local.'}</p>
   <button type="button" className="button secondary" disabled={!valid} onClick={()=>{if(image&&valid)onChange({image,model:{path:model,strength:1},vision:{path:vision,strength:1},weight,start,end,mode:fixedMode??mode});}}>{de?'IP-Adapter übernehmen':'Apply IP-Adapter'}</button>
   {value&&<button type="button" className="button secondary" onClick={()=>onChange(null)}><X size={15}/>{de?'IP-Adapter deaktivieren':'Disable IP-Adapter'}</button>}
  </fieldset>
  {value&&<p role="status" className="hub-hint">{de?'Aktive Einstellungen werden beim Generieren verwendet. Änderungen mit „Übernehmen“ aktivieren.':'Active settings are used for generation. Apply edits to activate them.'}</p>}
  {error&&<p role="alert" className="notice warning">{error}</p>}
 </details>;
}
