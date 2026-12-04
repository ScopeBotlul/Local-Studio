use super::*;

pub(super) struct ImportedInput { path: PathBuf, _guards: Vec<fs::File> }
impl Drop for ImportedInput { fn drop(&mut self) { let _ = fs::remove_file(&self.path); } }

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
        let Some(a) = &request.ip_adapter else { return Ok(false); };
        let mut changed = false;
        for (folder, model) in [("ipadapter", &a.model), ("clip_vision", &a.vision)] {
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
    pub(super) fn attach_ip_adapter(&self, client: &Client, request: &ImageRequest, source: &str, graph: &mut Value) -> Result<Option<ImportedInput>> {
        let Some(a) = &request.ip_adapter else { return Ok(None); };
        let object = |node: &str| client.get(format!("{ENDPOINT}/object_info/{node}")).send()
            .and_then(|r| r.error_for_status()).and_then(|r| r.json::<Value>()).map_err(|_| "comfy_connection".to_string());
        let loader = object("IPAdapterModelLoader")?;
        let vision = object("CLIPVisionLoader")?;
        let advanced = object("IPAdapterAdvanced")?;
        if advanced.get("IPAdapterAdvanced").is_none() { return Err("image_ip_adapter_nodes".into()); }
        let adapter_name = self.model_relative(Path::new(&a.model.path), "ipadapter").ok_or("image_ip_adapter_path")?;
        let vision_name = self.model_relative(Path::new(&a.vision.path), "clip_vision").ok_or("image_ip_adapter_path")?;
        let adapter_name = resolve_comfy_option(&loader,"IPAdapterModelLoader","ipadapter_file",&adapter_name).ok_or("image_ip_adapter_unavailable")?;
        let vision_name = resolve_comfy_option(&vision,"CLIPVisionLoader","clip_name",&vision_name).ok_or("image_ip_adapter_unavailable")?;
        for (key,value) in [("weight_type",a.mode.as_str()),("combine_embeds","concat"),("embeds_scaling","V only")] {
            if resolve_comfy_option(&advanced,"IPAdapterAdvanced",key,value).is_none() { return Err("image_ip_adapter_nodes".into()); }
        }
        let root = self.config.lock().map_err(|_| "comfy_storage")?.path.clone().ok_or("comfy_missing")?;
        let input = Path::new(&root).join("ComfyUI/input");
        fs::create_dir_all(&input).map_err(|_| "comfy_storage")?;
        let guards = crate::gallery::directory_guards(&input)?;
        let name = format!("local-studio-ip-{}.png",uuid::Uuid::new_v4());
        let path = input.join(&name);
        let bytes = crate::image_engine::reference::bytes(&a.image,Path::new(&a.image.path))?;
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|_| "comfy_storage")?;
        let imported = ImportedInput {path,_guards:guards};
        file.write_all(&bytes).and_then(|_| file.sync_all()).map_err(|_| "comfy_storage")?;
        drop(file);
        attach(graph,source,&adapter_name,&vision_name,&name,a);
        Ok(Some(imported))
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
#[cfg(test)]
mod tests {
    use super::*;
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
