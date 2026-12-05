use super::*;
#[test]
fn comic_roundtrip_retains_storyboard_references_seeds_and_protects_assets() {
    use super::super::comic::*;
    let tmp=tempfile::tempdir().unwrap();let projects=Projects::new(tmp.path()).unwrap();
    projects.new_project(tmp.path(),"Comic".into(),None,false).unwrap();
    let source=tmp.path().join("ref.png");image::RgbaImage::from_pixel(256,256,image::Rgba([120,30,40,255])).save(&source).unwrap();
    let p=projects.add(vec![source.to_string_lossy().into()]).unwrap();let asset=p.assets[0].id.clone();
    let mut settings=crate::image_engine::tests::request();settings.model_path.clear();
    let guide=Guide{asset_id:asset.clone(),model_path:"adapter.safetensors".into(),vision_path:"vision.safetensors".into(),weight:0.6,start:0.,end:1.,mode:"linear".into()};
    let character=Character{id:uuid(),name:"Hero".into(),prompt:"blue coat".into(),guide:Some(guide.clone())};
    let scene=Scene{id:uuid(),name:"First".into(),prompt:"walking".into(),characters:vec![character.id.clone()],seed:42,job_id:None,asset_id:Some(asset.clone()),composition:None,balloons:vec![Balloon{id:uuid(),text:"Hello".into(),x:0.1,y:0.1,width:0.6,height:0.2,size:24}]};
    let comic=Comic{settings,style_prompt:"ink".into(),negative_prompt:"blur".into(),style:Some(guide),composition:None,characters:vec![character],scenes:vec![scene],page_width:1600,page_height:2400,columns:2,rows:3,gutter:24};
    let creative=Creative{comic:Some(comic.clone()),revision:0,image:None,video:None};
      projects.store_creative(&p.id,0,creative).unwrap();assert_eq!(projects.remove(&asset).err().unwrap(),"creative_in_use");
      drop(projects);let projects=Projects::new(tmp.path()).unwrap();assert!(projects.snapshot().unwrap().unwrap().recovery);
      let recovered=projects.recover().unwrap();assert_eq!(recovered.creative.as_ref().unwrap().comic.as_ref().unwrap().scenes[0].seed,42);
    let target=tmp.path().join("comic.localstudio");projects.save(&target).unwrap();fs::remove_file(source).unwrap();
    let opened=projects.open(&target,tmp.path(),true).unwrap();let restored=opened.creative.unwrap().comic.unwrap();
    assert_eq!(restored.scenes[0].seed,42);assert_eq!(restored.characters[0].prompt,"blue coat");assert_eq!(restored.scenes[0].balloons[0].text,"Hello");
    let mut bad=restored.clone();bad.scenes[0].characters.push("missing".into());assert!(bad.validate(&opened.assets).is_err());
    bad=restored.clone();bad.scenes[0].balloons[0].width=2.;assert!(bad.validate(&opened.assets).is_err());
    bad=restored;bad.style.as_mut().unwrap().asset_id="missing".into();assert!(bad.validate(&opened.assets).is_err());
    let old:Creative=serde_json::from_str(r#"{"revision":0,"image":null,"video":null}"#).unwrap();assert!(old.comic.is_none());
}
#[test]
fn creative_roundtrip_original_protection_and_revisions() {
    let tmp = tempfile::tempdir().unwrap();
    let projects = Projects::new(tmp.path()).unwrap();
    projects
        .new_project(tmp.path(), "creative".into(), None, false)
        .unwrap();
    let source = tmp.path().join("source.png");
    image::RgbaImage::from_pixel(4, 4, image::Rgba([200, 100, 50, 255]))
        .save(&source)
        .unwrap();
    let p = projects.add(vec![source.to_string_lossy().into()]).unwrap();
    let a = &p.assets[0];
    let l = Layer {
        id: uuid(),
        name: "layer".into(),
        asset_id: a.id.clone(),
        x: 0.,
        y: 0.,
        width: 4.,
        height: 4.,
        rotation: 0.,
        opacity: 0.5,
        blend: Blend::Normal,
        visible: true,
        locked: false,
        group: None,
        operations: vec![],
        mask: None,
    };
    let mut doc = Creative {
        comic: None,
        revision: 0,
        image: Some(Canvas {
            width: 4,
            height: 4,
            background: None,
            layers: vec![l.clone()],
        }),
        video: None,
    };
    let rendered = canvas::render(&p, doc.image.as_ref().unwrap(), 4, 4).unwrap();
    assert_eq!(rendered.get_pixel(2, 2).0, [200, 100, 50, 128]);
    let saved = projects.store_creative(&p.id, 0, doc.clone()).unwrap();
    assert_eq!(saved.creative.as_ref().unwrap().revision, 1);
    assert!(projects.store_creative(&p.id, 0, doc.clone()).is_err());
    assert!(projects.remove(&a.id).is_err());
    let target = tmp.path().join("both.localstudio");
    projects.save(&target).unwrap();
    projects.close(false).unwrap();
    fs::remove_file(&source).unwrap();
    let opened = projects.open(&target, tmp.path(), false).unwrap();
    assert_eq!(
        serde_json::to_value(&opened.creative).unwrap(),
        serde_json::to_value(&saved.creative).unwrap()
    );
    assert_eq!(
        canvas::render(&opened, doc.image.as_ref().unwrap(), 4, 4).unwrap(),
        rendered
    );
    doc.image.as_mut().unwrap().layers.push(l);
    assert!(validate(&doc, &p.assets).is_err());
    doc.image.as_mut().unwrap().layers.pop();
    doc.image.as_mut().unwrap().layers[0].opacity = f64::NAN;
    assert!(validate(&doc, &p.assets).is_err());
    let mut bad = serde_json::to_value(&saved.creative).unwrap();
    bad["image"]["layers"][0]["command"] = serde_json::json!("execute");
    assert!(serde_json::from_value::<Creative>(bad).is_err());
}
#[test]
fn timeline_rejects_invalid_tracks_times_and_script_fields() {
    let mut t = Timeline {
        width: 1280,
        height: 720,
        fps: 30,
        background: "#000000".into(),
        tracks: vec![Track {
            id: uuid(),
            name: "Video".into(),
            audio: false,
            muted: false,
            locked: false,
        }],
        clips: vec![],
        captions: vec![Caption {
            id: uuid(),
            start: 0.,
            end: 2.,
            text: "A: ' % [x] ü".into(),
            size: 30,
            color: "#ffffff".into(),
            y: 0.9,
        }],
    };
    let check = |t: Timeline| {
        validate(
            &Creative {
                comic: None,
                revision: 0,
                image: None,
                video: Some(t),
            },
            &[],
        )
    };
    assert!(check(t.clone()).is_ok());
    t.width = 1281;
    assert!(check(t.clone()).is_err());
    t.width = 1280;
    t.captions[0].end = f64::INFINITY;
    assert!(check(t.clone()).is_err());
    t.captions[0].end = 2.;
    t.tracks.push(t.tracks[0].clone());
    assert!(check(t.clone()).is_err());
    t.tracks.pop();
    let mut value = serde_json::to_value(t).unwrap();
    value["filterGraph"] = serde_json::json!("movie=http://example.invalid");
    assert!(serde_json::from_value::<Timeline>(value).is_err());
}
