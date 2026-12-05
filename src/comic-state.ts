import type {ImageRequest,IpAdapter} from './image-api';
import type {CanvasDocument,Layer} from './creative-state';
export interface ComicGuide {assetId:string;modelPath:string;visionPath:string;weight:number;start:number;end:number;mode:IpAdapter['mode']}
export interface ComicCharacter {id:string;name:string;prompt:string;guide:ComicGuide|null}
export interface ComicBalloon {id:string;text:string;x:number;y:number;width:number;height:number;size:number}
export interface ComicScene {id:string;name:string;prompt:string;characters:string[];seed:number;jobId:string|null;assetId:string|null;composition:ComicGuide|null;balloons:ComicBalloon[]}
export interface ComicDocument {settings:ImageRequest;stylePrompt:string;negativePrompt:string;style:ComicGuide|null;composition:ComicGuide|null;characters:ComicCharacter[];scenes:ComicScene[];pageWidth:number;pageHeight:number;columns:number;rows:number;gutter:number}
export const comicId=()=>crypto.randomUUID();
export const newScene=():ComicScene=>({id:comicId(),name:'',prompt:'',characters:[],seed:crypto.getRandomValues(new Uint32Array(1))[0],jobId:null,assetId:null,composition:null,balloons:[]});
export function newComic(base:ImageRequest):ComicDocument{return {settings:{...base,engine:'comfy',reference:null,ipAdapter:null,conditioning:[],prompt:'draft',negativePrompt:''},stylePrompt:'',negativePrompt:'',style:null,composition:null,characters:[],scenes:[newScene()],pageWidth:1600,pageHeight:2400,columns:2,rows:3,gutter:24};}
export function scenePrompt(doc:ComicDocument,scene:ComicScene){return [doc.stylePrompt,...scene.characters.map(id=>doc.characters.find(c=>c.id===id)?.prompt??''),scene.prompt].map(s=>s.trim()).filter(Boolean).join(', ');}
export function sceneGuides(doc:ComicDocument,scene:ComicScene){return [doc.style,...scene.characters.map(id=>doc.characters.find(c=>c.id===id)?.guide),scene.composition??doc.composition].filter((g):g is ComicGuide=>!!g);}
export function reorderScene(scenes:ComicScene[],id:string,target:string){const result=[...scenes],from=result.findIndex(s=>s.id===id),to=result.findIndex(s=>s.id===target);if(from<0||to<0)return scenes;const [scene]=result.splice(from,1);result.splice(to,0,scene);return result;}
export function duplicateScene(scene:ComicScene):ComicScene{return {...structuredClone(scene),id:comicId(),jobId:null,balloons:scene.balloons.map(b=>({...b,id:comicId()}))};}
export function pageCells(doc:ComicDocument,page:number){const count=doc.columns*doc.rows,w=(doc.pageWidth-(doc.columns+1)*doc.gutter)/doc.columns,h=(doc.pageHeight-(doc.rows+1)*doc.gutter)/doc.rows;return doc.scenes.slice(page*count,(page+1)*count).map((scene,index)=>({scene,x:doc.gutter+(index%doc.columns)*(w+doc.gutter),y:doc.gutter+Math.floor(index/doc.columns)*(h+doc.gutter),width:w,height:h}));}
export function panelLayer(assetId:string,name:string,cell:{x:number;y:number;width:number;height:number},dimensions:{width:number;height:number}):Layer{const scale=Math.min(cell.width/dimensions.width,cell.height/dimensions.height);const width=dimensions.width*scale,height=dimensions.height*scale;return {id:comicId(),assetId,name,x:cell.x+(cell.width-width)/2,y:cell.y+(cell.height-height)/2,width,height,rotation:0,opacity:1,blend:'normal',visible:true,locked:false,group:null,operations:[],mask:null};}
export const pageCanvas=(doc:ComicDocument,layers:Layer[]):CanvasDocument=>({width:doc.pageWidth,height:doc.pageHeight,background:'#ffffff',layers});
// Text is rasterised locally with the system font; the existing layer renderer
// handles image compositing, previews, PNG/JPEG export and gallery metadata.
export function balloonOverlay(doc:ComicDocument,page:number):string{
 const canvas=document.createElement('canvas');canvas.width=doc.pageWidth;canvas.height=doc.pageHeight;const ctx=canvas.getContext('2d')!;
 for(const cell of pageCells(doc,page)){
  ctx.strokeStyle='#151515';ctx.lineWidth=3;ctx.strokeRect(cell.x,cell.y,cell.width,cell.height);
  for(const balloon of cell.scene.balloons){const x=cell.x+balloon.x*cell.width,y=cell.y+balloon.y*cell.height,w=balloon.width*cell.width,h=balloon.height*cell.height;
   ctx.fillStyle='#fff';ctx.beginPath();ctx.roundRect(x,y,w,h,Math.min(w,h)*.22);ctx.fill();ctx.stroke();
   ctx.beginPath();ctx.moveTo(x+w*.6,y+h);ctx.lineTo(x+w*.72,y+h+Math.min(24,cell.height*.05));ctx.lineTo(x+w*.8,y+h);ctx.closePath();ctx.fill();ctx.stroke();
   ctx.save();ctx.beginPath();ctx.rect(x+10,y+8,w-20,h-16);ctx.clip();ctx.fillStyle='#111';ctx.textAlign='center';ctx.textBaseline='top';ctx.font=`${balloon.size}px "Segoe UI",sans-serif`;
   let line='',ty=y+12;for(const paragraph of balloon.text.split('\n')){for(const word of paragraph.split(/\s+/)){const next=line?line+' '+word:word;if(ctx.measureText(next).width>w-26&&line){ctx.fillText(line,x+w/2,ty,w-24);ty+=balloon.size*1.25;line=word;}else line=next;}ctx.fillText(line,x+w/2,ty,w-24);ty+=balloon.size*1.25;line='';}ctx.restore();
  }
 }
 return canvas.toDataURL('image/png').split(',')[1];
}
