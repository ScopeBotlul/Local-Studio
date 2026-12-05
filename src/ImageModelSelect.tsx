import type {ImageModel} from './image-api';
import {displayPath,formatGigabytes} from './helpers';

export const modelDisplayName=(name:string)=>name.replace(/\.safetensors$/i,'');

export default function ImageModelSelect({id,label,models,loading,value,onChange,de,safetensorsOnly=false,disabled=false}:{
 id:string;label?:string;models:ImageModel[];loading:boolean;value:string;onChange:(path:string)=>void;de:boolean;safetensorsOnly?:boolean;disabled?:boolean;
}){
 const compatible=models.filter(model=>!safetensorsOnly||/\.safetensors$/i.test(model.path));
 const external=value&&!compatible.some(model=>model.path===value);
 return <><select id={id} aria-label={label} className="image-model-select" disabled={disabled||loading} value={value} onChange={event=>onChange(event.target.value)}>
  <option value="">{loading?(de?'Modelle werden erkannt …':'Identifying models …'):(de?'Modell auswählen …':'Select a model …')}</option>
  {external&&<option value={value}>{modelDisplayName(displayPath(value).split(/[\\/]/).pop()??value)}</option>}
  {compatible.map(model=><option key={model.id} value={model.path}>{modelDisplayName(model.name)} · {formatGigabytes(model.totalBytes,de?'de':'en')}{model.restricted?' · 18+':''}</option>)}
 </select>{!loading&&!compatible.length&&<p className="hub-hint">{de?'Keine passenden Checkpoints in der Bibliothek. Über die Dateiauswahl eine Datei wählen.':'No compatible checkpoints in the library. Choose a file using the file picker.'}</p>}</>;
}
