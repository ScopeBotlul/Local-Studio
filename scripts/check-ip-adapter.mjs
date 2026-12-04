// Isolated Windows release WebView; controlled engine discovery/queue admission.
// Image import and PNG preview use real Rust IPC. No GPU quality claim.
import assert from 'node:assert/strict';
import {chromium} from '@playwright/test';
import {spawn} from 'node:child_process';
import {promises as fs} from 'node:fs';
import path from 'node:path';
import net from 'node:net';
const root=path.resolve(import.meta.dirname,'..'),artifacts=path.join(root,'.artifacts',`ip-adapter-${Date.now()}`);
await fs.mkdir(artifacts,{recursive:true});const exe=path.join(artifacts,'Local Studio.exe');
await fs.copyFile(process.env.LOCAL_STUDIO_TEST_EXE||path.join(root,'src-tauri/target/release/local-studio.exe'),exe);
await fs.writeFile(path.join(artifacts,'portable.marker'),'isolated IP-Adapter UI test');
const socket=net.createServer();await new Promise(r=>socket.listen(0,'127.0.0.1',r));const port=socket.address().port;await new Promise(r=>socket.close(r));
let browser,child;const errors=[],evidence={passed:false};
try{
 child=spawn(exe,[],{cwd:root,windowsHide:true,stdio:'ignore',env:{...process.env,LOCAL_STUDIO_CONFIG_DIR:path.join(artifacts,'config'),WEBVIEW2_USER_DATA_FOLDER:path.join(artifacts,'webview'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${port}`}});
 for(let i=0;i<80&&!browser;i++){try{browser=await chromium.connectOverCDP(`http://127.0.0.1:${port}`,{timeout:1000});}catch{await new Promise(r=>setTimeout(r,500));}}
 assert(browser);const page=browser.contexts()[0].pages()[0];page.on('pageerror',e=>errors.push(String(e)));
 await page.getByRole('button',{name:/Studio einrichten|Set up studio/}).waitFor({timeout:60000});
 await page.route('**/assets/*.js',async route=>{
  const file=path.basename(new URL(route.request().url()).pathname);
  const body=(await fs.readFile(path.join(root,'dist/assets',file),'utf8')).replaceAll('window.__TAURI_INTERNALS__.invoke(', '(window.testInvoke??window.__TAURI_INTERNALS__.invoke)(');
  await route.fulfill({status:200,contentType:'text/javascript',body});
 });
 await page.reload();await page.getByRole('button',{name:/Studio einrichten|Set up studio/}).click({timeout:60000});
 const imageData=await page.evaluate(()=>{const c=document.createElement('canvas');c.width=768;c.height=512;const x=c.getContext('2d');x.fillStyle='#937cc9';x.fillRect(0,0,c.width,c.height);return c.toDataURL('image/png').split(',')[1];});
 const source=path.join(artifacts,'reference.png');await fs.writeFile(source,Buffer.from(imageData,'base64'));
 await page.evaluate(source=>{
  const real=window.__TAURI_INTERNALS__.invoke;window.testRealInvoke=real;window.testRequests=[];window.testSource=source;window.testMissingNodes=false;
  window.testInvoke=(command,args)=>{
   if(command==='image_model_catalog')return Promise.resolve([{id:'sdxl',name:'SDXL fixture',path:'C:\\fixture\\sdxl.safetensors',totalBytes:100,restricted:false}]);
   if(command==='plugin:dialog|open')return Promise.resolve(window.testSource);
   if(command==='image_probe')return Promise.resolve({ready:!args.hasIpAdapter||!window.testMissingNodes,family:'SDXL',modelBytes:100,missing:args.hasIpAdapter&&window.testMissingNodes?['image_ip_adapter_nodes']:[],runtime:'ComfyUI',device:'test',vramBytes:null});
   if(command==='image_generate'){window.testRequests.push(args.request);return Promise.reject('image_ip_adapter_unavailable');}
   return real(command,args);
  };
 },source);
 await page.getByRole('button',{name:/^Studio$/}).first().click();
 const tabs=page.getByRole('navigation',{name:/Studio-Werkzeuge|Studio tools/});await tabs.getByRole('button',{name:/Bild erstellen|Create image/}).click();
 await page.locator('#image-model-library').selectOption('C:\\fixture\\sdxl.safetensors');
 await page.getByLabel('Image prompt',{exact:true}).fill('A watercolor lighthouse on a rocky coast');
 const controls=page.locator('.ip-adapter-controls');await controls.locator('summary').click();
 await controls.getByRole('button',{name:/IP-Referenzbild wählen|Choose IP reference image/}).click();
 await controls.locator('img').waitFor();assert.equal(await controls.locator('img').evaluate(i=>i.naturalWidth),768);
 await controls.getByLabel('IP-Adapter model',{exact:true}).fill('C:\\fixture\\ip-adapter-plus_sdxl_vit-h.safetensors');
 await controls.getByLabel('IP-Adapter CLIP Vision',{exact:true}).fill('C:\\fixture\\clip-vision.safetensors');
 await controls.getByLabel('IP-Adapter Weight',{exact:true}).fill('0.75');await controls.getByLabel('IP-Adapter Start',{exact:true}).fill('0.15');await controls.getByLabel('IP-Adapter End',{exact:true}).fill('0.85');
 await controls.getByLabel('IP-Adapter mode',{exact:true}).selectOption('style transfer');
 await controls.getByRole('button',{name:/IP-Adapter übernehmen|Apply IP-Adapter/}).click();
 await page.waitForFunction(()=>!document.querySelector('[data-image-generate]').disabled);
 await page.locator('[data-image-generate]').click();await page.waitForFunction(()=>window.testRequests.length===1);
 const request=await page.evaluate(()=>window.testRequests[0]);assert.equal(request.engine,'comfy');assert.equal(request.ipAdapter.weight,0.75);assert.equal(request.ipAdapter.mode,'style transfer');assert.equal(request.ipAdapter.image.width,768);assert.notEqual(request.width,768);
 assert.equal(request.reference,null);assert.equal(request.ipAdapter.image.sha256.length,64);
 const actualError=await page.evaluate(async request=>{try{await window.testRealInvoke('image_generate',{request:{...request,engine:'vulkan'}});return '';}catch(e){return String(e);}},request);assert.equal(actualError,'image_ip_adapter_backend');
 await tabs.getByRole('button',{name:/GIF erstellen|^GIF$/}).click();await tabs.getByRole('button',{name:/Bild erstellen|Create image/}).click();
 await page.locator('.ip-adapter-controls summary').click();assert.equal(await page.getByLabel('IP-Adapter Weight',{exact:true}).inputValue(),'0.75');await page.locator('.ip-adapter-controls img').waitFor();
 await page.locator('.ip-adapter-controls summary').scrollIntoViewIfNeeded();
 await page.screenshot({path:path.join(artifacts,'controls.png')});
 await page.getByRole('button',{name:/IP-Adapter deaktivieren|Disable IP-Adapter/}).click();
 await page.getByLabel('IP-Adapter Start',{exact:true}).fill('0.95');assert(await page.getByRole('button',{name:/IP-Adapter übernehmen|Apply IP-Adapter/}).isDisabled());
 await page.getByLabel('IP-Adapter Start',{exact:true}).fill('0.15');
 await page.evaluate(()=>{window.testMissingNodes=true;});
 await page.getByRole('button',{name:/IP-Adapter übernehmen|Apply IP-Adapter/}).click();
 // Force a current probe instead of reusing the short advisory cache.
 await page.getByText(/Engine und Modellinformationen|Engine and model details/,{exact:true}).click();await page.getByRole('button',{name:/Erneut prüfen|Recheck/}).click();
 await page.getByText(/ComfyUI_IPAdapter_plus fehlt|ComfyUI_IPAdapter_plus is missing/).first().waitFor();assert(await page.locator('[data-image-generate]').isDisabled());
 assert.deepEqual(errors,[]);evidence.passed=true;evidence.request=request;evidence.scope='Real PNG import/preview, controlled ComfyUI payload, independent output size, restored selection/preview, invalid interval, disable, missing-node readiness and actual Rust rejection of Vulkan; no GPU generation.';
 await page.screenshot({path:path.join(artifacts,'studio.png')});console.log('PASS IP-Adapter:',artifacts);
}finally{
 await fs.writeFile(path.join(artifacts,'report.json'),JSON.stringify({...evidence,errors},null,2));await browser?.close().catch(()=>{});child?.kill();
}
