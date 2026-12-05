//! Comic metadata lives in the existing project container and asset store.
use super::*;
use base64::Engine;
use crate::image_engine::{ImageRequest,ImageReference};

#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Guide { pub asset_id:String,pub model_path:String,pub vision_path:String,pub weight:f32,pub start:f32,pub end:f32,pub mode:String }
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Character {pub id:String,pub name:String,pub prompt:String,pub guide:Option<Guide>}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Balloon {pub id:String,pub text:String,pub x:f64,pub y:f64,pub width:f64,pub height:f64,pub size:u32}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Scene {pub id:String,pub name:String,pub prompt:String,pub characters:Vec<String>,pub seed:u32,pub job_id:Option<String>,pub asset_id:Option<String>,pub composition:Option<Guide>,pub balloons:Vec<Balloon>}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Comic {pub settings:ImageRequest,pub style_prompt:String,pub negative_prompt:String,pub style:Option<Guide>,pub composition:Option<Guide>,pub characters:Vec<Character>,pub scenes:Vec<Scene>,pub page_width:u32,pub page_height:u32,pub columns:u32,pub rows:u32,pub gutter:u32}
impl Comic {
 pub fn guides(&self)->impl Iterator<Item=&Guide>{self.style.iter().chain(self.composition.iter()).chain(self.characters.iter().filter_map(|c|c.guide.as_ref())).chain(self.scenes.iter().filter_map(|s|s.composition.as_ref()))}
 pub fn referenced(&self,id:&str)->bool{self.guides().any(|g|g.asset_id==id)||self.scenes.iter().any(|s|s.asset_id.as_deref()==Some(id))}
 pub fn validate(&self,assets:&[Asset])->Result<()> {
  let text=|s:&str|max_text(s);let image=|id:&str|assets.iter().any(|a|a.id==id&&a.kind=="image");
  let mut settings=self.settings.clone();settings.prompt="draft".into();crate::image_engine::validate(&settings)?;
  if settings.adapters().next().is_some()||settings.reference.is_some()||!text(&self.style_prompt)||!text(&self.negative_prompt)||!(256..=8192).contains(&self.page_width)||!(256..=8192).contains(&self.page_height)||self.page_width as u64*self.page_height as u64>16_000_000||!(1..=4).contains(&self.columns)||!(1..=6).contains(&self.rows)||self.gutter>100||self.page_width<=(self.columns+1)*self.gutter||self.page_height<=(self.rows+1)*self.gutter {return Err("comic_parameters".into());}
  let mut ids=HashSet::new();for c in &self.characters {if !valid_id(&c.id)||!ids.insert(&c.id)||c.name.trim().is_empty()||c.name.len()>180||!text(&c.prompt){return Err("comic_parameters".into());}}
  let characters=ids.clone();ids.clear();
  for s in &self.scenes {if !valid_id(&s.id)||!ids.insert(&s.id)||s.name.len()>180||!text(&s.prompt)||s.characters.len()>14||s.characters.iter().collect::<HashSet<_>>().len()!=s.characters.len()||s.characters.iter().any(|id|!characters.contains(id))||s.asset_id.as_ref().is_some_and(|id|!image(id)){return Err("comic_parameters".into());}
   let mut b_ids=HashSet::new();for b in &s.balloons {if !valid_id(&b.id)||!b_ids.insert(&b.id)||!text(&b.text)||!(8..=160).contains(&b.size)||![b.x,b.y,b.width,b.height].iter().all(|n|n.is_finite()&&*n>=0.&&*n<=1.)||b.width<0.05||b.height<0.05||b.x+b.width>1.001||b.y+b.height>1.001{return Err("comic_parameters".into());}}
  }
  for g in self.guides(){if !image(&g.asset_id)||!g.weight.is_finite()||!(0.0..=2.0).contains(&g.weight)||!g.start.is_finite()||!g.end.is_finite()||g.start<0.||g.start>=g.end||g.end>1.||!["linear","style transfer","composition"].contains(&g.mode.as_str())||[&g.model_path,&g.vision_path].iter().any(|p|p.len()>32768||p.contains('\0')||!p.to_ascii_lowercase().ends_with(".safetensors")){return Err("comic_parameters".into());}}
  Ok(())
 }
}
fn max_text(s:&str)->bool{s.len()<=4000&&!s.contains('\0')}
#[tauri::command]
pub async fn comic_reference(id:String,asset_id:String,state:tauri::State<'_,Arc<Projects>>)->Result<ImageReference>{
 let state=state.inner().clone();tauri::async_runtime::spawn_blocking(move||{let p=state.creative_snapshot(&id)?;let (_,path,mut file,_guards)=Projects::creative_source(&p,&asset_id)?;if file.metadata().map_err(err)?.len()>24*1024*1024{return Err("comic_parameters".into());}let mut bytes=Vec::new();(&mut file).take(24*1024*1024+1).read_to_end(&mut bytes).map_err(err)?;if bytes.len()>24*1024*1024{return Err("comic_parameters".into());}let dimensions=image::ImageReader::new(std::io::Cursor::new(&bytes)).with_guessed_format().map_err(err)?.into_dimensions().map_err(err)?;let r=ImageReference{path:path.to_string_lossy().into(),sha256:format!("{:x}",Sha256::digest(&bytes)),width:dimensions.0,height:dimensions.1,strength:1.,mask:None};if crate::image_engine::valid_dimensions(r.width,r.height)&&crate::image_engine::reference::bytes(&r,&path).is_ok(){Ok(r)}else{Ok(crate::image_engine::edit::prepare(&path,Path::new(&p.directory))?.reference)}}).await.map_err(err)?
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct OverlayResult{project:Project,asset_id:String}
// Only a bounded, decoded PNG can become a project overlay. No destination paths.
#[tauri::command]
pub async fn comic_overlay(id:String,data:String,state:tauri::State<'_,Arc<Projects>>)->Result<OverlayResult>{
 let state=state.inner().clone();tauri::async_runtime::spawn_blocking(move||{
  if data.len()>32*1024*1024{return Err("comic_parameters".into());}let bytes=base64::engine::general_purpose::STANDARD.decode(data).map_err(err)?;
  let p=state.creative_snapshot(&id)?;let comic=p.creative.as_ref().and_then(|c|c.comic.as_ref()).ok_or("comic_parameters")?;
  let cursor=std::io::Cursor::new(&bytes);let mut decoder=png::Decoder::new(cursor);decoder.set_limits(png::Limits{bytes:80*1024*1024});let mut reader=decoder.read_info().map_err(err)?;
  if reader.info().width!=comic.page_width||reader.info().height!=comic.page_height||reader.info().animation_control.is_some()||reader.info().bit_depth!=png::BitDepth::Eight{return Err("comic_parameters".into());}
  let count=reader.output_buffer_size();if count>80*1024*1024{return Err("comic_parameters".into());}reader.next_frame(&mut vec![0;count]).map_err(err)?;
  let hash=format!("{:x}",Sha256::digest(&bytes));
  if let Some(asset)=p.assets.iter().find(|a|a.sha256==hash&&a.kind=="image"){return Ok(OverlayResult{asset_id:asset.id.clone(),project:p});}
  let path=Path::new(&p.directory).join(format!("comic-overlay-{}.png",uuid()));let _guards=gallery::directory_guards(Path::new(&p.directory))?;
  let mut file=OpenOptions::new().write(true).create_new(true).open(&path).map_err(err)?;file.write_all(&bytes).map_err(err)?;drop(file);
  let result=state.add_to(&id,vec![path.to_string_lossy().into()]);let _=fs::remove_file(path);let project=result?;let asset_id=project.assets.iter().find(|a|a.sha256==hash).ok_or("comic_parameters")?.id.clone();Ok(OverlayResult{project,asset_id})
 }).await.map_err(err)?
}
