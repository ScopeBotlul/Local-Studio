//! Local, immutable SDXL image conditioning inputs; independent of img2img size.
use super::*;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IpAdapter {
    pub image: ImageReference,
    pub model: ImageLora,
    pub vision: ImageLora,
    pub weight: f32,
    pub start: f32,
    pub end: f32,
    pub mode: String,
}
pub(crate) fn validate(a: &IpAdapter) -> Result<()> {
    reference::validate(&a.image, a.image.width, a.image.height)?;
    if a.image.mask.is_some() || !valid_dimensions(a.image.width, a.image.height)
        || !a.weight.is_finite() || !(0.0..=2.0).contains(&a.weight)
        || !a.start.is_finite() || !a.end.is_finite()
        || !(0.0..1.0).contains(&a.start) || a.end > 1.0 || a.start >= a.end
        || !["linear", "style transfer", "composition"].contains(&a.mode.as_str())
        || [&a.model, &a.vision].iter().any(|m| m.path.len() > 32768 || m.path.contains('\0') || !m.path.to_ascii_lowercase().ends_with(".safetensors"))
    { return Err("image_ip_adapter_parameters".into()); }
    Ok(())
}
pub(super) fn pin(a: &mut IpAdapter, cancel: &AtomicBool) -> Result<Vec<File>> {
    validate(a)?;
    let mut pins = Vec::new();
    for model in [&mut a.model, &mut a.vision] {
        let path = fs::canonicalize(&model.path).map_err(|_| "image_ip_adapter_path")?;
        pins.extend(crate::gallery::directory_guards(path.parent().ok_or("image_ip_adapter_path")?)?);
        let mut file = read_locked(&path).map_err(|_| "image_ip_adapter_path")?;
        // Validate the bounded safetensors header; never accept pickle weights.
        if model_library::safetensors(&path, &mut (16 * 1024 * 1024)).map_err(|_| "image_ip_adapter_path")? != (true, false) { return Err("image_ip_adapter_path".into()); }
        let digest = sha(&mut file, Some(cancel), |_| {})?;
        if model.sha256.as_deref().is_some_and(|expected| expected != digest) { return Err("image_ip_adapter_changed".into()); }
        model.path = path.to_string_lossy().into();
        model.sha256 = Some(digest);
        pins.push(file);
    }
    Ok(pins)
}
pub(super) fn prepare(request: &ImageRequest, directory: &Path, resume: bool) -> Result<()> {
    for (index,a) in request.adapters().enumerate() {
        let data = reference::bytes(&a.image, Path::new(&a.image.path))?;
        let path = directory.join(input_name(index));
        if resume {
            reference::bytes(&a.image, &path)?;
        } else {
            let _pins = crate::gallery::directory_guards(directory)?;
            let mut file = OpenOptions::new().write(true).create_new(true).open(path).map_err(|_| "image_storage")?;
            file.write_all(&data).and_then(|_| file.sync_all()).map_err(|_| "image_storage")?;
        }
    }
    Ok(())
}

pub(crate) fn input_name(index:usize) -> String { if index==0 { "ip-adapter.png".into() } else { format!("ip-adapter-{index}.png") } }
#[cfg(test)]
pub(crate) fn fixture(image: ImageReference) -> IpAdapter {
    IpAdapter { image, model: ImageLora {path:"adapter.safetensors".into(),strength:1.,sha256:None}, vision: ImageLora {path:"vision.safetensors".into(),strength:1.,sha256:None}, weight:0.6,start:0.,end:1.,mode:"linear".into() }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn ip_adapter_validates_independent_size_and_rejects_unsupported_routes() {
        let mut r = super::super::tests::request();
        r.model_path="sdxl.safetensors".into();
        let a = fixture(ImageReference {path:"image.png".into(),sha256:"a".repeat(64),width:768,height:512,strength:1.,mask:None});
        r.ip_adapter=Some(a.clone());
        assert!(super::super::validate(&r).is_ok()); // output and reference dimensions differ
        for value in [f32::NAN,-0.1,2.1] { let mut bad=a.clone();bad.weight=value;assert!(validate(&bad).is_err()); }
        for (start,end) in [(0.8,0.2),(1.,1.),(0.,f32::NAN),(-0.1,0.8),(0.,1.1)] { let mut bad=a.clone();bad.start=start;bad.end=end;assert!(validate(&bad).is_err()); }
        r.engine=ImageBackend::Vulkan;assert_eq!(super::super::validate(&r).unwrap_err(),"image_ip_adapter_backend");
        r.engine=ImageBackend::Auto;r.model_path="qwen.gguf".into();assert!(super::super::validate(&r).is_err());
        r.model_path="sdxl.safetensors".into();r.reference=Some(a.image.clone());assert!(super::super::validate(&r).is_err());
        r.reference=None;
        let mut legacy=serde_json::to_value(&r).unwrap();legacy.as_object_mut().unwrap().remove("ipAdapter");
        assert!(serde_json::from_value::<ImageRequest>(legacy).unwrap().ip_adapter.is_none());
    }
    #[test]
    fn ip_adapter_pins_hashes_and_snapshots_reference_bytes() {
        let t=tempfile::tempdir().unwrap();
        let image=t.path().join("source.png");
        let mut data=Vec::new();{let mut encoder=png::Encoder::new(&mut data,256,256);encoder.set_color(png::ColorType::Rgb);encoder.set_depth(png::BitDepth::Eight);encoder.write_header().unwrap().write_image_data(&vec![80;256*256*3]).unwrap();}
        fs::write(&image,&data).unwrap();
        let mut a=fixture(ImageReference{path:image.to_string_lossy().into(),sha256:format!("{:x}",Sha256::digest(&data)),width:256,height:256,strength:1.,mask:None});
        let header=serde_json::to_vec(&json!({"weight":{"dtype":"F32","shape":[1],"data_offsets":[0,4]}})).unwrap();
        let mut bytes=(header.len() as u64).to_le_bytes().to_vec();bytes.extend(header);bytes.extend([0u8;4]);
        for (name,model) in [("adapter.safetensors",&mut a.model),("vision.safetensors",&mut a.vision)] {let path=t.path().join(name);fs::write(&path,&bytes).unwrap();model.path=path.to_string_lossy().into();}
        let cancel=AtomicBool::new(false);
        let pins=pin(&mut a,&cancel).unwrap();assert_eq!(a.model.sha256.as_ref().unwrap().len(),64);
        assert!(fs::write(&a.model.path,b"changed").is_err());drop(pins);
        let mut r=super::super::tests::request();r.ip_adapter=Some(a.clone());r.conditioning=vec![a.clone()];
        let out=t.path().join("job");fs::create_dir(&out).unwrap();prepare(&r,&out,false).unwrap();
        for (i,adapter) in r.adapters_mut().enumerate(){adapter.image.path=out.join(input_name(i)).to_string_lossy().into();}
        assert_eq!(fs::read(out.join("ip-adapter-1.png")).unwrap(),data);
        fs::remove_file(image).unwrap();prepare(&r,&out,true).unwrap();assert_eq!(fs::read(out.join("ip-adapter.png")).unwrap(),data);
        a.model.sha256=Some("0".repeat(64));assert_eq!(pin(&mut a,&cancel).err().unwrap(),"image_ip_adapter_changed");
    }
}
