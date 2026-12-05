// Real recovered project and native close handler. Update package/arming are labelled fixtures; no installer is executed.
import assert from 'node:assert/strict';
import {chromium} from '@playwright/test';
import {spawn} from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import net from 'node:net';
const root=path.resolve(import.meta.dirname,'..');
const artifacts=path.join(root,'.artifacts',`update-recovery-${Date.now()}`);
await fs.mkdir(artifacts,{recursive:true});
const exe=path.join(artifacts,'Local Studio.exe');
await fs.copyFile(process.env.LOCAL_STUDIO_TEST_EXE??path.join(root,'src-tauri/target/debug/local-studio.exe'),exe);
await fs.writeFile(path.join(artifacts,'portable.marker'),'isolated recovery test');
let child,browser,page;const errors=[],report={passed:false};
async function start(){
 const socket=net.createServer();await new Promise(r=>socket.listen(0,'127.0.0.1',r));const port=socket.address().port;await new Promise(r=>socket.close(r));
 child=spawn(exe,[],{windowsHide:true,stdio:'ignore',env:{...process.env,LOCAL_STUDIO_CONFIG_DIR:path.join(artifacts,'config'),WEBVIEW2_USER_DATA_FOLDER:path.join(artifacts,'webview'),WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${port}`}});
 for(let i=0;i<80;i++){try{browser=await chromium.connectOverCDP(`http://127.0.0.1:${port}`,{timeout:1000});break;}catch{await new Promise(r=>setTimeout(r,500));}}
 assert(browser);page=browser.contexts()[0].pages()[0];await page.setViewportSize({width:1440,height:940});page.on('pageerror',e=>errors.push(String(e)));
 await page.waitForFunction(()=>!!window.__TAURI_INTERNALS__);const version=await page.evaluate(async()=>{const b=await window.__TAURI_INTERNALS__.invoke('bootstrap');await window.__TAURI_INTERNALS__.invoke('save_settings',{settings:{...b.settings,autoUpdateCheck:false}});return b.version;});report.version=version;if(process.env.LOCAL_STUDIO_TEST_EXE)assert.equal(version,JSON.parse(await fs.readFile(path.join(root,'package.json'),'utf8')).version);
}
async function stop(){await browser?.close().catch(()=>{});browser=null;if(child&&child.exitCode===null){const exited=new Promise(r=>child.once('exit',r));child.kill();await exited;}child=null;}
async function comic(){await page.getByRole('button',{name:/^Studio$/}).first().click();await page.getByRole('navigation',{name:/Studio-Werkzeuge|Studio tools/}).getByRole('button',{name:'Comic Studio'}).click();return page.locator('.comic-studio');}
async function saved(predicate){for(let i=0;i<100;i++){const p=await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('project_snapshot'));if(predicate(p))return p;await new Promise(r=>setTimeout(r,100));}throw Error('Project autosave did not persist expected comic state');}
try{
 await start();await page.getByRole('button',{name:/Studio einrichten|Set up studio/}).click({timeout:60000});
 let studio=await comic();await studio.getByRole('button',{name:/Comic im Projekt anlegen|Create comic in project/}).click();await studio.getByLabel('Scene prompt',{exact:true}).fill('Update recovery scene');
 const original=await saved(p=>p?.creative?.comic?.scenes[0].prompt==='Update recovery scene');
 await page.evaluate(()=>window.dispatchEvent(new Event('local-studio-exit')));
 let exit=page.getByRole('dialog',{name:/Local Studio beenden|Close Local Studio/});await exit.waitFor();assert(await exit.getByRole('checkbox').isChecked());await exit.getByRole('button',{name:/^Abbrechen$|^Cancel$/}).click();
 await stop();await start();studio=await comic();await studio.getByRole('button',{name:/Comic fortsetzen|Resume comic/}).waitFor();
 const recovered=await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('project_snapshot'));assert(recovered.recovery);assert(recovered.dirty);assert.equal(recovered.id,original.id);
 page.on('console',message=>{if(message.text().startsWith('UPDATE_EXIT_EVIDENCE '))report.calls=JSON.parse(message.text().slice('UPDATE_EXIT_EVIDENCE '.length));});
 await page.addInitScript(()=>{
  const real=window.fetch;window.updateExitTest={arm:0,clean:0,save:0};
  const status={phase:'available',portable:false,latest:{version:'99.0.0',publishedAt:'2026-12-05T00:00:00Z',notes:'CONTROLLED UPDATE FIXTURE - no installer',installer:{url:'https://example.invalid/test.exe',size:1,sha256:'0'.repeat(64)},portable:{url:'https://example.invalid/test.zip',size:1,sha256:'0'.repeat(64)}},received:1,total:1,error:null};
  window.fetch=async(input,options)=>{const url=new URL(typeof input==='string'?input:input.url);const command=decodeURIComponent(url.pathname).slice(1);if(url.hostname==='ipc.localhost'){
   if(['update_status','update_check'].includes(command))return new Response(JSON.stringify(status),{headers:{'Content-Type':'application/json','Tauri-Response':'ok'}});
   if(command==='update_download'){status.phase='ready';return new Response(JSON.stringify(status),{headers:{'Content-Type':'application/json','Tauri-Response':'ok'}});}
   if(command==='update_arm'){window.updateExitTest.arm++;return new Response('null',{headers:{'Content-Type':'application/json','Tauri-Response':'ok'}});}
   if(command==='mark_clean_exit'){window.updateExitTest.clean++;console.log('UPDATE_EXIT_EVIDENCE '+JSON.stringify(window.updateExitTest));}
   if(command==='project_save'||command==='plugin:dialog|save')window.updateExitTest.save++;
  }return real.call(window,input,options);};
 });
 await page.evaluate(async()=>{const b=await window.__TAURI_INTERNALS__.invoke('bootstrap');await window.__TAURI_INTERNALS__.invoke('save_settings',{settings:{...b.settings,autoUpdateCheck:true}});});
 async function offer(){await page.reload();await page.setViewportSize({width:1440,height:940});await page.getByRole('button',{name:/^Update installieren$|^Install update$/}).click();exit=page.getByRole('dialog',{name:/Local Studio beenden|Close Local Studio/});await exit.waitFor();assert.equal(await exit.getByRole('checkbox').count(),0);}
 await offer();await exit.getByRole('button',{name:/^Abbrechen$|^Cancel$/}).click();assert.equal(await page.evaluate(()=>window.updateExitTest.arm),0);assert((await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('project_snapshot'))).recovery);
 await offer();await page.screenshot({path:path.join(artifacts,'exit.png')});const closed=page.waitForEvent('close',{timeout:15000});await exit.getByRole('button',{name:/^Beenden$|^Close$/}).click();await closed;
 assert.deepEqual(report.calls,{arm:1,clean:1,save:0});await stop();await start();const preserved=await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('project_snapshot'));assert.equal(preserved.id,original.id);assert.equal(preserved.creative.comic.scenes[0].prompt,'Update recovery scene');assert(preserved.recovery);assert.deepEqual(errors,[]);
 Object.assign(report,{passed:true,scope:'Active dirty project defaults to saving; recovered dirty project has no hidden save choice; cancelled update does not arm; subsequent confirmed update reaches controlled arm and actual clean exit without project save; workspace survives restart. No installer executed.'});console.log('PASS update recovery:',artifacts);
}finally{if(page&&!page.isClosed()){await page.screenshot({path:path.join(artifacts,'last.png')}).catch(()=>{});await fs.writeFile(path.join(artifacts,'last.txt'),await page.locator('body').innerText().catch(()=>''));}await fs.writeFile(path.join(artifacts,'report.json'),JSON.stringify({...report,errors},null,2));await stop();}
