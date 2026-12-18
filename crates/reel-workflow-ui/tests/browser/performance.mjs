// Native-admitted synthetic fixtures; no provider calls or project writes.
import assert from "node:assert/strict";
import {spawn, execFileSync} from "node:child_process";
import {mkdtempSync, readFileSync, writeFileSync, mkdirSync, rmSync} from "node:fs";
import {tmpdir} from "node:os";
import path from "node:path";
import {createHash} from "node:crypto";
import {createInterface} from "node:readline";
import {chromium} from "playwright";
import {parseHostTiming, assertHostBudget, summarizeHostTimings} from "./host-timings.mjs";

const binary=path.resolve(process.env.REEL_BOARD_BINARY ?? "../../../../target/workflow-ui/debug/reel-workflow-ui"+(process.platform==="win32"?".exe":""));
const example=path.join(path.dirname(binary),"examples","synthetic"+(process.platform==="win32"?".exe":""));
const iterations=Number(process.env.REEL_BENCHMARK_RUNS ?? 5);
assert.ok(Number.isInteger(iterations)&&iterations>=3&&iterations<=20,"Use 3–20 benchmark runs.");
const temporary=mkdtempSync(path.join(tmpdir(),"reel-board-performance-"));
const artifacts=process.env.REEL_QA_ARTIFACTS;
let browser;
const reports=[];

function fixture(template,manyCues,watched,longText) {
  const board=structuredClone(template);
  board.title=manyCues?"Synthetic 2,048-cue board":"Synthetic shared-cue board";
  board.tasks={};board.approvals=[];
  if(manyCues)board.languages=board.languages.slice(0,1);
  board.scenes=Array.from({length:64},(_,i)=>({id:`scene-${i}`,title:`Scene ${i}`}));
  board.units=[];board.cues=[];
  const picture=template.units[0].versions.filter(v=>v.designation==="selected");
  const cues=new Map();
  for(let i=0;i<2048;i++){
    const semantic=`event-${i}`,spans=[];
    for(const language of board.languages){
      const id=`cue-${manyCues?i:Math.floor(i/1024)}`,key=`${language.id}/${id}`;
      let cue=cues.get(key);
      if(!cue){
        cue={...structuredClone(template.cues.find(c=>c.language===language.id)),id,semantic_id:id,title:`Synthetic ${key}`,markers:[]};
        cues.set(key,cue);board.cues.push(cue);
      }
      const sample=manyCues?0:i%1024;
      cue.markers.push({semantic_id:semantic,word:`Marker ${i}`,sample});
      spans.push({language:language.id,cue_id:id,start_sample:sample,end_sample:sample+1});
    }
    board.units.push({id:`unit-${i}`,story_id:`story-${Math.floor(i/32)}`,display_id:`C${i}`,semantic_id:semantic,scene_id:`scene-${Math.floor(i/32)}`,title:`Synthetic item ${i}`,versions:structuredClone(picture),spans});
  }
  if(watched){
    board.tasks=structuredClone(template.tasks);
    board.tasks["redraw-c002"].outputs["picture.png"].unit_id="unit-1";
    board.units[1].task="redraw-c002";
  }
  if(longText)for(const cue of board.cues)cue.text="Mañana en el café. Shared transcript token. ".repeat(250);
  return board;
}

async function startHost(boardPath,pin) {
  const host=spawn(binary,[process.platform==="win32"?"serve":"serve-snapshot",boardPath,pin,"--max-seconds","300",...(process.platform==="win32"?["--timings"]:[])],{stdio:["ignore","pipe","pipe"]});
  try{
    const url=await new Promise((resolve,reject)=>{
      const lines=createInterface({input:host.stdout});
      const timer=setTimeout(()=>reject(new Error("Performance host startup timeout")),15000);
      const finish=(error,url)=>{clearTimeout(timer);lines.close();error?reject(error):resolve(url);};
      lines.once("line",line=>{try{finish(null,JSON.parse(line).url);}catch{finish(new Error("Invalid host startup"));}});
      host.once("exit",()=>finish(new Error("Performance host exited")));
      host.once("error",()=>finish(new Error("Build the board binary and synthetic example first.")));
    });
    return {host,url};
  }catch(error){await stopHost(host);throw error;}
}
async function stopHost(host) {
  if(host.pid&&host.exitCode===null){const exited=new Promise(resolve=>host.once("exit",resolve));host.kill();await exited;}
}

// Test-only decorators measure the actual embedded modules through their public
// API. The implementation body is fetched from the host, never rewritten. No
// performance globals or logging are added to the shipped application.
async function instrument(page,manualOnly) {
  if(manualOnly)await page.addInitScript(()=>{
    // Isolate post-throttle manual requests from the board's automatic poll.
    // Other timers (including metadata deadlines) retain their normal behavior.
    const interval=globalThis.setInterval;
    globalThis.setInterval=(callback,delay,...args)=>delay===2000?0:interval(callback,delay,...args);
  });
  await page.addInitScript(()=>{
    globalThis.__boardPerformance={index:[],cues:[],review:[],metadata:[]};
    const fetchOriginal=globalThis.fetch;
    globalThis.fetch=async(...args)=>{
      const start=performance.now(),response=await fetchOriginal(...args);
      if(String(args[0])!=="state.json")return response;
      const headers=performance.now();
      if(response.status===304){
        __boardPerformance.metadata.push({host_timing:response.headers.get("server-timing"),status:304,headers_ms:headers-start,body_ms:0,parse_ms:0,bytes:0});
        return response;
      }
      response.json=async()=>{
        const readStart=performance.now(),text=await response.text(),parseStart=performance.now();
        const value=JSON.parse(text);
        __boardPerformance.metadata.push({host_timing:response.headers.get("server-timing"),status:response.status,headers_ms:headers-start,body_ms:parseStart-readStart,parse_ms:performance.now()-parseStart,bytes:new TextEncoder().encode(text).length});
        return value;
      };
      return response;
    };
  });
  for(const name of ["index","cues","review"]){
    let implementation;
    await page.route(`**/board-${name}-implementation.mjs`,route=>{
      assert.ok(implementation,"Implementation must be fetched before its decorator imports it.");
      return route.fulfill({body:implementation,contentType:"application/javascript"});
    });
    await page.route(`**/board-${name}.mjs`,async route=>{
      const response=await route.fetch();assert.equal(response.status(),200);
      implementation=await response.text();
      const body=name==="index"?`
        export * from './board-index-implementation.mjs';
        import {createViewIndexCache as create} from './board-index-implementation.mjs';
        export function createViewIndexCache(){const get=create(),seen=new WeakSet();return (...args)=>{
          const start=performance.now(),result=get(...args),hit=seen.has(result);seen.add(result);
          const ms=performance.now()-start;
          // Both legacy joined documents and shared source arrays are measured.
          // Count normalized source characters, not engine heap allocation.
          const sources=hit?[]:[...new Set([...result.unitSearch.values(),...result.cueSearch.values()].flat())];
          __boardPerformance.index.push({ms,hit,...(hit?{}:{search_characters:sources.reduce((sum,text)=>sum+text.length,0)})});return result;
        };}
      `:name==="review"?`
        import {buildReviewProjection as build} from './board-review-implementation.mjs';
        export function buildReviewProjection(...args){const start=performance.now();try{return build(...args);}finally{__boardPerformance.review.push(performance.now()-start);}}
      `:`
        import {createCueSheet as create} from './board-cues-implementation.mjs';
        export function createCueSheet(options){const sheet=create(options);return {...sheet,render(context){
          const start=performance.now();try{return sheet.render(context);}finally{__boardPerformance.cues.push(performance.now()-start);}
        }};}
      `;
      await route.fulfill({body,contentType:"application/javascript"});
    });
  }
}

const summary=values=>{
  const sorted=[...values].sort((a,b)=>a-b);
  return {samples:sorted.length,median:sorted[Math.floor(sorted.length/2)],p95:sorted[Math.ceil(sorted.length*.95)-1],max:sorted.at(-1)};
};
const paint=page=>page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
try{
  execFileSync(example,["create",path.join(temporary,"sample")]);
  const template=JSON.parse(readFileSync(path.join(temporary,"sample","board.json")));
  browser=await chromium.launch({headless:true,...(process.env.REEL_BROWSER_PATH?{executablePath:process.env.REEL_BROWSER_PATH}:{})});
  const profiles=[{manyCues:false,watched:false},{manyCues:true,watched:false},{manyCues:false,watched:false,longText:true}];
  // Unix snapshots do not observe journals. The Windows profile includes an
  // actual returned result and lets every refresh pass the native throttle.
  if(process.platform==="win32"){
    execFileSync(example,["advance",path.join(temporary,"sample")]);
    profiles.push({manyCues:false,watched:true});
    profiles.push({manyCues:false,watched:true,candidateLoad:true});
  }
  for(const {manyCues,watched,longText,candidateLoad} of profiles){
    let board=fixture(template,manyCues,watched,longText);
    if(candidateLoad){
      const root=path.join(temporary,"candidate-load");mkdirSync(root);
      writeFileSync(path.join(root,"board.json"),JSON.stringify(board));
      execFileSync(example,["candidate-load",root]);
      board=JSON.parse(readFileSync(path.join(root,"board.json")));
    }
    const raw=JSON.stringify(board),pin=createHash("sha256").update(raw).digest("hex");
    const boardPath=path.join(temporary,"benchmark.json");writeFileSync(boardPath,raw);
    // Admission uses the native validator, not intercepted state responses.
    execFileSync(binary,["check",boardPath,pin]);
    const {host,url}=await startHost(boardPath,pin),runs=[];
    try{
      for(let run=0;run<iterations;run++){
        const context=await browser.newContext({viewport:{width:1440,height:1100},reducedMotion:"reduce"});
        try{
          const page=await context.newPage(),errors=[];let previews=0;
          page.on("pageerror",error=>errors.push(error.message));
          page.on("request",request=>{if(new URL(request.url()).pathname.includes("/media/"))previews++;});
          await instrument(page,watched);
          const start=performance.now();await page.goto(url);
          await page.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");
          await paint(page);const usable=performance.now()-start;
          assert.equal(await page.locator(".unit-card").count(),60);
          const markerButtons=await page.locator("#markers button").count();
          assert.equal(markerButtons,manyCues?1:60,"Selected marker DOM is bounded independently of cue length.");
          const retainedMarker=await page.locator("#markers button").first().elementHandle();
          assert.equal(await page.locator(".cue-group").count(),0,"Never-opened cues must not allocate DOM.");
          assert.equal(await page.locator(".attention-item").count(),0,"Never-opened overview must not allocate review buttons.");
          await page.waitForFunction(()=>document.querySelector("#storyboard img")?.complete&&document.getElementById("audio").readyState>=1);
          const initial=await page.evaluate(()=>structuredClone(__boardPerformance));
          const nodes=await page.locator("body *").count(),before=previews;
          assert.ok(before<=2,"One shared picture and the selected audio are the only initial preview requests.");
          const refreshTimes=async()=>{
            const times=[];
            for(let i=0;i<3;i++){
              if(watched)await new Promise(resolve=>setTimeout(resolve,800));
              const start=performance.now();await page.locator("#refresh").evaluate(button=>button.click());
              await page.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");
              times.push(performance.now()-start);
            }
            return times;
          };
          const hiddenRefresh=await refreshTimes();
          await paint(page);const repeatedPreviews=previews-before;
          assert.equal(repeatedPreviews,0,"Unchanged refresh must not request previews again.");
          assert.equal(await page.locator(".cue-group").count(),0);
          const reveal=await page.locator("#cue-tab").evaluate(button=>{const start=performance.now();button.click();return performance.now()-start;});
          assert.equal(await page.locator(".cue-group").count(),manyCues?60:2);
          const revealedNodes=await page.locator("body *").count();
          assert.equal(await page.locator(".attention-item").count(),0);
          await page.locator("#attention > summary").click();await paint(page);
          const overviewButtons=await page.locator(".attention-item").count(),overviewNodes=await page.locator("body *").count();
          assert.equal(overviewButtons,candidateLoad?60:watched?1:0,"Opened overview is bounded independently of full queue size.");
          const retainedAttention=watched?await page.locator(".attention-item").first().elementHandle():null;
          const mountedRefresh=await refreshTimes();
          if(retainedAttention){assert.equal(await retainedAttention.evaluate(button=>button.isConnected),true);await retainedAttention.dispose();}
          assert.equal(await retainedMarker.evaluate(button=>button.isConnected),true,"Unchanged observations preserve marker nodes.");await retainedMarker.dispose();
          assert.equal(previews,before,"Mounted refresh must not reload unchanged previews either.");
          const search=await page.evaluate(()=>{
            const input=document.getElementById("search"),start=performance.now();
            input.value="unit-2047";input.dispatchEvent(new Event("input"));return performance.now()-start;
          });
          assert.equal(await page.locator(".unit-card").count(),1);
          if(longText){
            await page.locator("#search").fill("CAFE unit-2047");
            assert.equal(await page.locator(".unit-card").count(),1,"Search terms can match shared transcript and local item fields together.");
          }
          for(const filter of ["missing","candidates","observations","all"])await page.locator("#review-filter").selectOption(filter);
          const current=await page.evaluate(()=>structuredClone(__boardPerformance));
          assert.equal(current.metadata.filter(m=>m.status===200).length,1,"Unchanged observations transfer their JSON body only once.");
          assert.ok(current.metadata.filter(m=>m.status===304).length>=6,"Every unchanged manual refresh is body-free.");
          assert.equal(current.index.filter(i=>!i.hit).length,1,"Unchanged observations reuse their language index.");
          assert.equal(current.review.length,1,"Unchanged refreshes, queue mounting and search reuse the review projection.");
          if(longText)assert.ok(initial.index.filter(i=>!i.hit).every(i=>i.search_characters<=Buffer.byteLength(raw)),"Shared transcript search sources stay within this fixture's manifest-byte budget.");
          assert.deepEqual(errors,[]);
          const hostTimings=[];
          if(process.platform==="win32"){
            for(const observation of current.metadata){
              const timing=parseHostTiming(observation.host_timing);
              assertHostBudget(timing,{watches:Object.keys(board.tasks).length,...(observation.status===304?{outcome:watched?"reused":"fixed",replays:0}:run===0?{replays:Object.keys(board.tasks).length,projectionReuses:0}:{})});
              hostTimings.push(timing);
            }
          }else assert.ok(current.metadata.every(observation=>observation.host_timing===null));
          const changed=[];
          if(watched){
            // Separate protocol timings from browser rendering. Toggle only
            // extra entries in this disposable journal; retained exact results
            // must survive recovery and each read must observe a new revision.
            const [task,watch]=Object.entries(board.tasks)[0],journal=watch.journal;
            const target=Object.values(watch.outputs)[0].unit_id;
            const selected=board.units.find(unit=>unit.id===target).versions;
            let revision=0,tag;
            for(let i=0;i<6;i++){
              if(i%2===0){for(const name of ["extra-a","extra-b"])writeFileSync(path.join(journal,name),"unexpected");}
              else {for(const name of ["extra-a","extra-b"])rmSync(path.join(journal,name));}
              await new Promise(resolve=>setTimeout(resolve,800));
              const start=performance.now(),response=await context.request.get(new URL("state.json",url).href,{headers:tag?{"If-None-Match":tag}:{}});
              const body=await response.body(),elapsed=performance.now()-start;
              const hostTiming=parseHostTiming(response.headers()["server-timing"]);
              assertHostBudget(hostTiming,{watches:Object.keys(board.tasks).length,outcome:"projected",refused:i%2===0?1:0,replays:0,projectionReuses:1});
              hostTimings.push(hostTiming);
              assert.equal(response.status(),200,"Each changed journal observation requires a full response.");
              tag=response.headers().etag;
              assert.equal(tag,`"${createHash("sha256").update(body).digest("hex")}"`);
              const value=JSON.parse(body);
              assert.ok(value.revision>revision);revision=value.revision;
              assert.equal(value.tasks[task].state,i%2===0?"needs-recovery":"publishing");
              const unit=value.units.find(unit=>unit.id===target);
              assert.equal(unit.versions.length,selected.length+Object.keys(watch.outputs).length);
              assert.deepEqual(unit.versions.slice(0,selected.length).map(version=>version.asset),selected.map(version=>version.asset));
              if(candidateLoad)assert.equal(value.units.reduce((sum,item)=>sum+item.versions.filter(version=>version.designation==="candidate").length,0),1024,"All declared returned pictures remain projected during recovery and repair.");
              changed.push({ms:elapsed,bytes:body.length});
              await response.dispose();
            }
          }
          runs.push({usable_ms:usable,nodes,marker_buttons:markerButtons,revealed_nodes:revealedNodes,overview_buttons:overviewButtons,overview_nodes:overviewNodes,reveal_ms:reveal,initial_previews:before,repeat_previews:repeatedPreviews,search_ms:search,hidden_refresh_ms:hiddenRefresh,mounted_refresh_ms:mountedRefresh,initial,current,changed,hostTimings});
        }finally{await context.close();}
      }
      const report={profile:candidateLoad?"1024-candidates":watched?"watched-shared-cues":longText?"shared-long-text":manyCues?"2048-cues":"shared-cues",journal_watches:Object.keys(board.tasks).length,declared_outputs:Object.values(board.tasks).reduce((sum,watch)=>sum+Object.keys(watch.outputs).length,0),post_throttle_refresh:watched,automatic_polling:!watched,units:board.units.length,cues:board.cues.length,languages:board.languages.length,manifest_bytes:Buffer.byteLength(raw),runs:iterations,
        host_timings:summarizeHostTimings(runs.flatMap(run=>run.hostTimings),summary),
        first_usable_ms:summary(runs.map(r=>r.usable_ms)),nodes:summary(runs.map(r=>r.nodes)),marker_buttons:summary(runs.map(r=>r.marker_buttons)),revealed_nodes:summary(runs.map(r=>r.revealed_nodes)),opened_overview_buttons:summary(runs.map(r=>r.overview_buttons)),opened_overview_nodes:summary(runs.map(r=>r.overview_nodes)),first_reveal_ms:summary(runs.map(r=>r.reveal_ms)),initial_preview_requests:summary(runs.map(r=>r.initial_previews)),repeat_preview_requests:summary(runs.map(r=>r.repeat_previews)),
        metadata_bytes:summary(runs.flatMap(r=>r.current.metadata.map(m=>m.bytes))),full_metadata_bytes:summary(runs.flatMap(r=>r.current.metadata.filter(m=>m.status===200).map(m=>m.bytes))),not_modified_responses:summary(runs.map(r=>r.current.metadata.filter(m=>m.status===304).length)),metadata_headers_ms:summary(runs.flatMap(r=>r.current.metadata.map(m=>m.headers_ms))),metadata_body_ms:summary(runs.flatMap(r=>r.current.metadata.map(m=>m.body_ms))),metadata_parse_ms:summary(runs.flatMap(r=>r.current.metadata.map(m=>m.parse_ms))),
        initial_index_ms:summary(runs.flatMap(r=>r.initial.index.filter(i=>!i.hit).map(i=>i.ms))),search_characters:summary(runs.flatMap(r=>r.initial.index.filter(i=>!i.hit).map(i=>i.search_characters))),cached_index_ms:summary(runs.flatMap(r=>r.current.index.filter(i=>i.hit).map(i=>i.ms))),
        review_projection_ms:summary(runs.flatMap(r=>r.initial.review)),review_projection_builds:summary(runs.map(r=>r.current.review.length)),
        initial_cues_ms:summary(runs.flatMap(r=>r.initial.cues)),first_reveal_cues_ms:summary(runs.map(r=>r.current.cues[0])),subsequent_cues_ms:summary(runs.flatMap(r=>r.current.cues.slice(1))),hidden_refresh_ms:summary(runs.flatMap(r=>r.hidden_refresh_ms)),mounted_refresh_ms:summary(runs.flatMap(r=>r.mounted_refresh_ms)),search_ms:summary(runs.map(r=>r.search_ms)),changed_observation_ms:summary(runs.flatMap(r=>r.changed.map(c=>c.ms))),changed_observation_bytes:summary(runs.flatMap(r=>r.changed.map(c=>c.bytes)))};
      reports.push(report);console.log(JSON.stringify(report));
    }finally{await stopHost(host);}
  }
  if(artifacts){mkdirSync(artifacts,{recursive:true});writeFileSync(path.join(artifacts,"native-board-performance.json"),JSON.stringify({schema:"reel.synthetic-board-performance.v1",platform:process.platform,browser:browser.version(),reports},null,2));}
}finally{await browser?.close();rmSync(temporary,{recursive:true,force:true,maxRetries:5,retryDelay:200});}
