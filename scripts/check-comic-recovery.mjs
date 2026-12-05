// Actual project recovery after restarting an isolated app. No inference or user data.
import assert from 'node:assert/strict';
import {chromium} from '@playwright/test';
import {spawn} from 'node:child_process';
import fs from 'node:fs/promises';
import path from 'node:path';
import net from 'node:net';
const root=path.resolve(import.meta.dirname,'..');
const artifacts=path.join(root,'.artifacts',`comic-recovery-${Date.now()}`);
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
 let studio=await comic();await studio.getByRole('button',{name:/Comic im Projekt anlegen|Create comic in project/}).click();
 await studio.getByLabel('Comic style prompt').fill('Recovery style');await studio.getByLabel('Scene prompt',{exact:true}).fill('Preserved scene');await studio.getByLabel('Scene seed').fill('12345');
 const original=await saved(p=>p?.creative?.comic?.scenes[0].seed===12345&&p.creative.comic.stylePrompt==='Recovery style');report.original=original;await stop();
 await start();studio=await comic();const prompt=studio.getByLabel('Scene prompt',{exact:true}),picker=studio.getByRole('combobox',{name:'Comic model selection'});
 await studio.getByRole('button',{name:/Comic fortsetzen|Resume comic/}).waitFor();assert(await prompt.isDisabled());assert(await picker.isDisabled());
 await page.screenshot({path:path.join(artifacts,'before.png')});
 await studio.getByRole('button',{name:/Comic fortsetzen|Resume comic/}).click();await page.waitForFunction(()=>!document.querySelector('[aria-label="Scene prompt"]')?.matches(':disabled'));
 const recovered=await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('project_snapshot'));assert.equal(recovered.id,original.id);assert.equal(recovered.recovery,false);assert.equal(recovered.creative.comic.scenes[0].seed,12345);assert.equal(await prompt.inputValue(),'Preserved scene');
 await prompt.fill('Editable after recovery');await studio.getByLabel('Comic model',{exact:true}).fill('C:\\test-only\\comic.safetensors');
 await page.waitForFunction(()=>!document.querySelector('#comic-model-library')?.disabled);await picker.selectOption('');assert.equal(await studio.getByLabel('Comic model',{exact:true}).inputValue(),'');
 await studio.getByLabel('Comic style prompt').fill('Changed after recovery');await saved(p=>p?.creative?.comic?.stylePrompt==='Changed after recovery'&&p.creative.comic.scenes[0].prompt==='Editable after recovery');
 assert.deepEqual(errors,[]);await page.screenshot({path:path.join(artifacts,'after.png')});Object.assign(report,{passed:true,scope:'Real restart, read-only recovery, explicit resume, preserved project/scene/seed, editable dropdown and text fields, actual autosave; no inference.'});console.log('PASS Comic recovery:',artifacts);
}finally{if(page&&!page.isClosed()){await page.screenshot({path:path.join(artifacts,'last.png')}).catch(()=>{});await fs.writeFile(path.join(artifacts,'last.txt'),await page.locator('body').innerText().catch(()=>''));report.project=await page.evaluate(()=>window.__TAURI_INTERNALS__.invoke('project_snapshot')).catch(()=>null);}await fs.writeFile(path.join(artifacts,'report.json'),JSON.stringify({...report,errors},null,2));await stop();}
