// Bundled release UI and real project/composition/export IPC; no inference fixtures or GPU run.
import assert from 'node:assert/strict';
import {chromium} from '@playwright/test';
import {spawn} from 'node:child_process';
import fs from 'node:fs/promises';import path from 'node:path';import net from 'node:net';
const root=path.resolve(import.meta.dirname,'..'),artifacts=path.join(root,'.artifacts',`comic-release-${Date.now()}`);await fs.mkdir(artifacts,{recursive:true});
const exe=path.join(artifacts,'Local Studio.exe');await fs.copyFile(path.join(root,'src-tauri/target/release/local-studio.exe'),exe);await fs.writeFile(path.join(artifacts,'portable.marker'),'isolated comic test');
await fs.cp(path.join(root,'.tools/video-runtime'),path.join(artifacts,'video-runtime'),{recursive:true});
const sock=net.createServer();await new Promise(r=>sock.listen(0,'127.0.0.1',r));const port=sock.address().port;await new Promise(r=>sock.close(r));
let child,browser;const errors=[],evidence={passed:false};
try{
 child=spawn(exe,[],{windowsHide:true,stdio:'ignore',env:{...process.env,LOCAL_STUDIO_CONFIG_DIR:path.join(artifacts,'config'),WEBVIEW2_USER_DATA_FOLDER:path.join(artifacts,'webview'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${port}`}});
 for(let i=0;i<80&&!browser;i++){try{browser=await chromium.connectOverCDP(`http://127.0.0.1:${port}`,{timeout:1000});}catch{await new Promise(r=>setTimeout(r,500));}}assert(browser);
 const page=browser.contexts()[0].pages()[0];await page.setViewportSize({width:1440,height:940});page.on('pageerror',e=>errors.push(String(e)));
 await page.getByRole('button',{name:/Studio einrichten|Set up studio/}).click({timeout:60000});
 const version=await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('bootstrap').then(b=>b.version));assert.equal(version,JSON.parse(await fs.readFile(path.join(root,'package.json'),'utf8')).version);
 await page.getByRole('button',{name:/^Studio$/}).first().click();const tabs=page.getByRole('navigation',{name:/Studio-Werkzeuge|Studio tools/});
 const names=await tabs.getByRole('button').allTextContents();assert.equal(names[1],'Comic Studio');await tabs.getByRole('button',{name:'Comic Studio'}).click();
 const studio=page.locator('.comic-studio');await studio.getByRole('button',{name:/Comic im Projekt anlegen|Create comic in project/}).click();
 const modelPicker=studio.getByRole('combobox',{name:'Comic model selection'});await page.waitForFunction(()=>!document.querySelector('#comic-model-library')?.disabled);assert.equal(await modelPicker.inputValue(),'');
 await studio.getByLabel('Comic style prompt').fill('watercolor comic');await studio.getByRole('button',{name:/Charakter hinzufügen|Add character/}).click();
 await studio.locator('summary').filter({hasText:/Neuer Charakter|New character/}).click();await studio.getByLabel('Character name').fill('Ada');await studio.getByLabel('Character prompt').fill('Ada, red coat');
 await studio.getByLabel('Scene prompt',{exact:true}).fill('walking through a garden');
 await studio.getByRole('button',{name:/Szene hinzufügen|Add scene/}).click();await studio.getByLabel('Scene prompt',{exact:true}).fill('looking at the sunset');
 await page.waitForTimeout(1000);
 const data=await page.evaluate(()=>{const c=document.createElement('canvas');c.width=c.height=512;const x=c.getContext('2d');x.fillStyle='#426890';x.fillRect(0,0,512,512);return c.toDataURL('image/png').split(',')[1];});const source=path.join(artifacts,'fixture.png');await fs.writeFile(source,Buffer.from(data,'base64'));
 const saved=await page.evaluate(async({source,artifacts})=>{const call=window.__TAURI_INTERNALS__.invoke;let p=await call('project_add',{sources:[source]});const a=p.assets.at(-1),d=p.creative.comic;const guide={assetId:a.id,modelPath:'C:\\fixture\\adapter.safetensors',visionPath:'C:\\fixture\\vision.safetensors',weight:.6,start:0,end:1,mode:'style transfer'};d.settings.modelPath='C:\\fixture\\sdxl.safetensors';d.style=guide;d.composition={...guide,mode:'composition',weight:.4};d.characters[0].guide={...guide,mode:'linear',weight:.8};for(const s of d.scenes){s.characters=[d.characters[0].id];s.assetId=a.id;s.balloons=[{id:crypto.randomUUID(),text:'Hello, Ada!',x:.1,y:.1,width:.65,height:.3,size:28}];}p=await call('project_creative_save',{id:p.id,expected:p.creative.revision,creative:p.creative});const target=artifacts+'\\comic.localstudio';await call('project_save',{path:target});return {id:p.id,target,sceneCount:d.scenes.length};},{source,artifacts});assert.equal(saved.sceneCount,2);
 await page.reload();await page.setViewportSize({width:1440,height:940});await tabs.getByRole('button',{name:'Comic Studio'}).waitFor({timeout:60000});await tabs.getByRole('button',{name:'Comic Studio'}).click();
 await studio.getByLabel('Scene prompt',{exact:true}).waitFor();assert.equal(await modelPicker.inputValue(),'C:\\fixture\\sdxl.safetensors');await page.waitForFunction(()=>document.querySelector('.comic-preview')?.complete);
 const style=studio.locator('.comic-settings > details').first();await style.locator('summary').first().click();await style.locator('.ip-adapter-controls summary').click();
 assert(await style.getByLabel('IP-Adapter mode',{exact:true}).isDisabled());assert.equal(await style.getByLabel('IP-Adapter mode',{exact:true}).inputValue(),'style transfer');await style.locator('summary').first().click();
 await studio.getByRole('button',{name:/Seite zusammensetzen|Compose page/}).click();await studio.locator('.comic-pages img').waitFor({timeout:60000});
 const before=await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('project_snapshot'));assert(before.creative.image.layers.length>=3);
 await studio.getByRole('button',{name:/^Seite exportieren$|^Export page$/}).click();await studio.getByText(/Comicseite in Galerie exportiert|Comic page exported to gallery/).waitFor({timeout:60000});
 const result=await page.evaluate(async()=>{window.testInvoke=undefined;const p=await window.__TAURI_INTERNALS__.invoke('project_snapshot');await window.__TAURI_INTERNALS__.invoke('project_save',{path:p.path});return p;});assert.equal(result.creative.comic.scenes.length,2);assert.equal(result.creative.comic.scenes[0].balloons[0].text,'Hello, Ada!');
 const files=await fs.readdir(path.join(artifacts,'Local-Studio-Data/gallery'));assert(files.some(n=>n.endsWith('.png')));assert.deepEqual(errors,[]);
 await page.screenshot({path:path.join(artifacts,'comic.png')});evidence.passed=true;evidence.scope='Bundled release UI and real IPC version, project save/load with references and two scenes, fixed guide modes, actual layer composition and PNG gallery export with speech bubbles; no inference.';evidence.version=version;console.log('PASS Comic Studio:',artifacts);
}finally{if(browser){const p=browser.contexts()[0]?.pages()[0];await p?.screenshot({path:path.join(artifacts,'last.png')}).catch(()=>{});await fs.writeFile(path.join(artifacts,'last.txt'),await p?.locator('body').innerText().catch(()=>''));}await fs.writeFile(path.join(artifacts,'report.json'),JSON.stringify({...evidence,errors},null,2));await browser?.close().catch(()=>{});child?.kill();}
