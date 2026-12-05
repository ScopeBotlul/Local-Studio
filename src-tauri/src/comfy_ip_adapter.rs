use super::*;

pub(super) struct ImportedInput { path: PathBuf, _guards: Vec<fs::File>, file:Option<fs::File> }
impl Drop for ImportedInput { fn drop(&mut self) { drop(self.file.take());let _ = fs::remove_file(&self.path); } }

impl Comfy {
    pub fn ip_adapter_missing(&self) -> Vec<String> {
        let Ok(client) = client(Duration::from_secs(3)) else { return vec!["comfy_connection".into()]; };
        for node in ["IPAdapterModelLoader", "IPAdapterAdvanced", "CLIPVisionLoader", "LoadImage"] {
            let info = client.get(format!("{ENDPOINT}/object_info/{node}")).send()
                .and_then(|r| r.error_for_status()).and_then(|r| r.json::<Value>());
            match info {
                Err(_) => return vec!["comfy_connection".into()],
                Ok(info) if info.get(node).is_none() => return vec!["image_ip_adapter_nodes".into()],
                _ => {}
            }
        }
        vec![]
    }
    pub(super) fn conditioning_paths(&self, folder: &str) -> Result<Vec<PathBuf>> {
        let values = self.config.lock().map_err(|_| "comfy_storage")?.conditioning_paths.get(folder).cloned().unwrap_or_default();
        Ok(values.iter().filter_map(|value| {
            let path = Path::new(value);
            (path.is_dir() && model_library::no_links(path).is_ok()).then(|| fs::canonicalize(path).ok()).flatten()
        }).collect())
    }
    pub(super) fn register_conditioning(&self, request: &ImageRequest) -> Result<bool> {
        if request.adapters().next().is_none() { return Ok(false); }
        let mut changed = false;
        for (folder, model) in request.adapters().flat_map(|a|[("ipadapter", &a.model), ("clip_vision", &a.vision)]) {
            // Already inside a registered ComfyUI model directory: no restart needed.
            if self.model_relative(Path::new(&model.path), folder).is_some() { continue; }
            let parent = Path::new(&model.path).parent().ok_or("image_ip_adapter_path")?;
            model_library::no_links(parent).map_err(|_| "image_ip_adapter_path")?;
            let parent = fs::canonicalize(parent).map_err(|_| "image_ip_adapter_path")?;
            if parent.to_string_lossy().chars().any(char::is_control) { return Err("image_ip_adapter_path".into()); }
            let mut config = self.config.lock().map_err(|_| "comfy_storage")?;
            let paths = config.conditioning_paths.entry(folder.into()).or_default();
            if !paths.iter().any(|p| fs::canonicalize(p).ok().as_ref() == Some(&parent)) {
                paths.push(parent.to_string_lossy().into()); changed = true;
            }
        }
        if changed { self.save()?; self.write_extra_model_paths()?; }
        Ok(changed)
    }
    pub(super) fn attach_ip_adapter(&self, client: &Client, request: &ImageRequest, source: &str, graph: &mut Value) -> Result<Vec<ImportedInput>> {
        let mut imported=Vec::new();let mut current=source.to_owned();
        let object=|node:&str|client.get(format!("{ENDPOINT}/object_info/{node}")).send().and_then(|r|r.error_for_status()).and_then(|r|r.json::<Value>()).map_err(|_|"comfy_connection".to_string());
        if request.adapters().next().is_none(){return Ok(imported);}
        let loader=object("IPAdapterModelLoader")?;let vision=object("CLIPVisionLoader")?;let advanced=object("IPAdapterAdvanced")?;
        let cache=!request.conditioning.is_empty();
        if cache && (object("IPAdapterEncoder")?.get("IPAdapterEncoder").is_none() || object("IPAdapterEmbeds")?.get("IPAdapterEmbeds").is_none()) {return Err("image_ip_adapter_cache_nodes".into());}
        let root=self.config.lock().map_err(|_|"comfy_storage")?.path.clone().ok_or("comfy_missing")?;let input=Path::new(&root).join("ComfyUI/input");fs::create_dir_all(&input).map_err(|_|"comfy_storage")?;
        for (index,a) in request.adapters().enumerate() {
            let adapter_name=self.model_relative(Path::new(&a.model.path),"ipadapter").ok_or("image_ip_adapter_path")?;
            let vision_name=self.model_relative(Path::new(&a.vision.path),"clip_vision").ok_or("image_ip_adapter_path")?;
            let adapter_name=resolve_comfy_option(&loader,"IPAdapterModelLoader","ipadapter_file",&adapter_name).ok_or("image_ip_adapter_unavailable")?;
            let vision_name=resolve_comfy_option(&vision,"CLIPVisionLoader","clip_name",&vision_name).ok_or("image_ip_adapter_unavailable")?;
            for (key,value) in [("weight_type",a.mode.as_str()),("combine_embeds","concat"),("embeds_scaling","V only")] {if resolve_comfy_option(&advanced,"IPAdapterAdvanced",key,value).is_none(){return Err("image_ip_adapter_nodes".into());}}
            let guards=crate::gallery::directory_guards(&input)?;
            let name=format!("local-studio-ip-{}.png",a.image.sha256);let path=input.join(&name);
            let bytes=crate::image_engine::reference::bytes(&a.image,Path::new(&a.image.path))?;
            if path.exists() {
                if crate::image_engine::reference::bytes(&a.image,&path)?!=bytes{return Err("image_reference_changed".into());}
                if !imported.iter().any(|entry:&ImportedInput|entry.path==path){let pin=crate::gallery::lock_file(&path)?;imported.push(ImportedInput{path:path.clone(),_guards:guards,file:Some(pin)});}
            } else {match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file)=>{file.write_all(&bytes).and_then(|_|file.sync_all()).map_err(|_|"comfy_storage")?;drop(file);let pin=crate::gallery::lock_file(&path)?;imported.push(ImportedInput{path,_guards:guards,file:Some(pin)});},
                Err(error) if error.kind()==std::io::ErrorKind::AlreadyExists=>return Err("image_reference_changed".into()),
                Err(_)=>return Err("comfy_storage".into())
            }}
            if cache {current=attach_cached(graph,&current,&adapter_name,&vision_name,&name,a,index);}
            else {attach(graph,&current,&adapter_name,&vision_name,&name,a);current="ip_apply".into();}
        }
        graph["5"]["inputs"]["model"]=json!([current,0]);Ok(imported)
    }

}
fn attach(graph: &mut Value, source: &str, model: &str, vision: &str, image: &str, a: &crate::image_engine::IpAdapter) {
    graph["ip_model"] = json!({"class_type":"IPAdapterModelLoader","inputs":{"ipadapter_file":model}});
    graph["ip_vision"] = json!({"class_type":"CLIPVisionLoader","inputs":{"clip_name":vision}});
    graph["ip_image"] = json!({"class_type":"LoadImage","inputs":{"image":image}});
    graph["ip_apply"] = json!({"class_type":"IPAdapterAdvanced","inputs":{
        "model":[source,0],"ipadapter":["ip_model",0],"clip_vision":["ip_vision",0],"image":["ip_image",0],
        "weight":a.weight,"weight_type":a.mode,"combine_embeds":"concat","start_at":a.start,"end_at":a.end,"embeds_scaling":"V only"
    }});
    graph["5"]["inputs"]["model"] = json!(["ip_apply",0]);
}
fn attach_cached(graph:&mut Value,source:&str,model:&str,vision:&str,image:&str,a:&crate::image_engine::IpAdapter,index:usize)->String {
    // Stable encoding nodes exclude prompt, seed and application weight. ComfyUI's
    // input-signature cache can reuse CPU embeddings between sequential scenes.
    let key=format!("{:x}",Sha256::digest(format!("{}|{}|{}|{:?}|{:?}",a.image.sha256,model,vision,a.model.sha256,a.vision.sha256).as_bytes()));
    let model_key=format!("{:x}",Sha256::digest(format!("{}|{:?}",model,a.model.sha256).as_bytes()));let vision_key=format!("{:x}",Sha256::digest(format!("{}|{:?}",vision,a.vision.sha256).as_bytes()));
    let model_id=format!("comic_model_{model_key}");let vision_id=format!("comic_vision_{vision_key}");let image_id=format!("comic_image_{key}");let embed_id=format!("comic_embed_{key}");let apply=format!("comic_apply_{index}");
    graph[&model_id]=json!({"class_type":"IPAdapterModelLoader","inputs":{"ipadapter_file":model}});
    graph[&vision_id]=json!({"class_type":"CLIPVisionLoader","inputs":{"clip_name":vision}});
    graph[&image_id]=json!({"class_type":"LoadImage","inputs":{"image":image}});
    graph[&embed_id]=json!({"class_type":"IPAdapterEncoder","inputs":{"ipadapter":[model_id,0],"clip_vision":[vision_id,0],"image":[image_id,0],"weight":1.0}});
    graph[&apply]=json!({"class_type":"IPAdapterEmbeds","inputs":{"model":[source,0],"ipadapter":[model_id,0],"pos_embed":[embed_id,0],"neg_embed":[embed_id,1],"weight":a.weight,"weight_type":a.mode,"start_at":a.start,"end_at":a.end,"embeds_scaling":"V only"}});apply
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comic_input_is_readable_but_immutable_until_cleanup() {
        let t=tempfile::tempdir().unwrap();let path=t.path().join("input.png");fs::write(&path,b"input").unwrap();
        let pin=crate::gallery::lock_file(&path).unwrap();
        let input=ImportedInput{path:path.clone(),_guards:crate::gallery::directory_guards(t.path()).unwrap(),file:Some(pin)};
        assert_eq!(fs::read(&path).unwrap(),b"input");assert!(fs::write(&path,b"changed").is_err());
        drop(input);assert!(!path.exists());
    }
    #[test]
    fn comic_embeddings_are_shared_across_weights_and_seeds_but_invalidated_by_inputs() {
        let image=crate::image_engine::ImageReference{path:"image.png".into(),sha256:"a".repeat(64),width:512,height:512,strength:1.,mask:None};
        let mut a=crate::image_engine::ip_adapter::fixture(image);let mut graph=json!({});
        let first=attach_cached(&mut graph,"1","adapter","vision","ref.png",&a,0);
        a.weight=1.2;a.mode="composition".into();let second=attach_cached(&mut graph,&first,"adapter","vision","ref.png",&a,1);
        assert_eq!(graph.as_object().unwrap().values().filter(|v|v["class_type"]=="IPAdapterEncoder").count(),1);
        assert_eq!(graph[&second]["inputs"]["model"],json!([first,0]));
        a.image.sha256="b".repeat(64);attach_cached(&mut graph,&second,"adapter","vision","second.png",&a,2);
        assert_eq!(graph.as_object().unwrap().values().filter(|v|v["class_type"]=="IPAdapterEncoder").count(),2);
        assert_eq!(graph.as_object().unwrap().values().filter(|v|v["class_type"]=="IPAdapterModelLoader").count(),1);
    }
    #[test]
    fn ip_adapter_graph_conditions_after_loras_and_preserves_text_and_vae() {
        let image=crate::image_engine::ImageReference {path:"image.png".into(),sha256:"a".repeat(64),width:512,height:512,strength:1.,mask:None};
        let mut a=crate::image_engine::ip_adapter::fixture(image);a.start=0.1;a.end=0.8;a.mode="style transfer".into();
        let mut graph=json!({"2":{"inputs":{"clip":["9",1]}},"6":{"inputs":{"vae":["1",2]}}});
        attach(&mut graph,"9","nested\\adapter.safetensors","vision.safetensors","image.png",&a);
        assert_eq!(graph["5"]["inputs"]["model"],json!(["ip_apply",0]));
        assert_eq!(graph["ip_apply"]["inputs"]["model"],json!(["9",0]));
        assert_eq!(graph["ip_apply"]["inputs"]["image"],json!(["ip_image",0]));
        assert_eq!(graph["ip_apply"]["inputs"]["end_at"],json!(a.end));
        assert_eq!(graph["ip_apply"]["inputs"]["weight_type"],"style transfer");
        assert_eq!(graph["2"]["inputs"]["clip"],json!(["9",1]));
        assert_eq!(graph["6"]["inputs"]["vae"],json!(["1",2]));
    }
    #[test]
    fn ip_adapter_registers_external_folders_without_moving_weights() {
        let t=tempfile::tempdir().unwrap();let config=t.path().join("config");fs::create_dir(&config).unwrap();
        let weights=t.path().join("weights's");fs::create_dir(&weights).unwrap();
        let comfy=Comfy::new_with_checkpoints(&config,Some(weights.clone())).unwrap();
        let mut request=crate::image_engine::tests::request();
        let image=crate::image_engine::ImageReference {path:"image.png".into(),sha256:"a".repeat(64),width:512,height:512,strength:1.,mask:None};
        let mut a=crate::image_engine::ip_adapter::fixture(image);
        a.model.path=weights.join("adapter.safetensors").to_string_lossy().into();a.vision.path=weights.join("vision.safetensors").to_string_lossy().into();request.ip_adapter=Some(a);
        assert!(comfy.register_conditioning(&request).unwrap());assert!(!comfy.register_conditioning(&request).unwrap());
        let yaml=fs::read_to_string(config.join("comfy-extra-model-paths.yaml")).unwrap();
        assert!(yaml.contains("ipadapter: '.'"));assert!(yaml.contains("clip_vision: '.'"));assert!(yaml.contains("weights''s"));
    }
}
