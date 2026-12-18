import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {writeFileSync} from "node:fs";
import path from "node:path";

// Sanitized observation stress fixture with real host-served synthetic WAVs.
// This qualifies browser resource lifetime, not native journal admission/custody.
export async function checkAuditionLifetime({browser,url,template,artifacts}) {
  const view=structuredClone(template),cue=view.cues.find(cue=>cue.language==="es"),scene=view.scenes[0];
  view.tasks={};view.approvals=[];view.scenes=[scene];view.languages=view.languages.filter(language=>language.id==="es");
  view.cues=Array.from({length:180},(_,i)=>({...structuredClone(cue),id:`lifetime-${i}`,title:`Lifetime cue ${i}`}));
  view.units=view.cues.map((cue,i)=>({...structuredClone(template.units[0]),id:`lifetime-unit-${i}`,scene_id:scene.id,spans:[{...template.units[0].spans.find(span=>span.language==="es"),cue_id:cue.id}]}));
  const candidate=(i,cueId)=>({cue:{id:cueId,language:"es"},task:`lifetime-task-${i}`,label:`Lifetime audition ${i}`,asset:{...cue.selected_take,logical_id:`voice/lifetime-${i}`},preview:cue.preview});
  view.cue_candidates=view.cues.map((cue,i)=>candidate(i,cue.id));
  // More than the 128-entry position budget on one page, as well as many pages.
  for(let i=180;i<310;i++)view.cue_candidates.push(candidate(i,"lifetime-0"));
  view.basis_sha256="audition-lifetime";view.revision++;
  const errors=[],samples=[],retired=[];
  const snapshot=async(page,stage)=>{
    const sample=await page.evaluate(stage=>({stage,groups:document.querySelectorAll(".cue-group").length,players:document.querySelectorAll(".cue-candidate audio").length,nodes:document.querySelectorAll("body *").length}),stage);
    samples.push(sample);assert.ok(sample.players<=1);assert.ok(sample.groups<=61);return sample;
  };
  let baseline;
  if(process.env.REEL_AUDITION_BENCHMARK_BASE){
    const code=execFileSync("git",["show",`${process.env.REEL_AUDITION_BENCHMARK_BASE}:crates/reel-workflow-ui/src/board-cues.mjs`],{cwd:path.resolve("../../../.."),encoding:"utf8"});
    const page=await browser.newPage();
    try{
      await page.route("**/state.json",route=>route.fulfill({json:view}));
      await page.route("**/board-cues.mjs",route=>route.fulfill({body:code,contentType:"application/javascript"}));
      await page.goto(url);await page.locator("#open-reference:enabled").waitFor();await page.locator("#cue-tab").click();
      for(let i=0;i<2;i++)await page.locator("#cue-next").click();
      baseline=await page.evaluate(()=>({groups:document.querySelectorAll(".cue-group").length,players:document.querySelectorAll(".cue-candidate audio").length,nodes:document.querySelectorAll("body *").length}));
    }finally{await page.close();}
  }
  const page=await browser.newPage();page.on("pageerror",error=>errors.push(error.message));
  try{
    await page.route("**/state.json",route=>route.fulfill({json:view}));
    // Keep test transitions deterministic; manual refresh still uses real UI code.
    await page.addInitScript(()=>{
      const interval=globalThis.setInterval;
      globalThis.setInterval=(callback,delay,...args)=>delay===2000?0:interval(callback,delay,...args);
    });
    await page.goto(url);await page.locator("#open-reference:enabled").waitFor();await page.locator("#cue-tab").click();
    assert.equal((await snapshot(page,"mounted")).players,0,"Visible auditions must not allocate media before listening.");
    const row=i=>page.locator(".cue-candidate").filter({has:page.locator("strong",{hasText:new RegExp(`^Lifetime audition ${i}$`)})});
    const listen=async i=>{
      await row(i).locator("button").filter({hasText:/^(Listen to|Resume|Retry) audition$/}).evaluate(button=>button.click());
      const player=page.locator(".cue-candidate audio");
      await player.evaluate(async audio=>{audio.loop=true;await audio.play();});
      await page.waitForFunction(()=>document.querySelector(".cue-candidate audio")?.readyState>=1);
      return player;
    };
    let player=await listen(0);
    await player.evaluate(audio=>{audio.pause();audio.currentTime=0.6;});
    const first=await player.elementHandle();retired.push(first);
    await page.locator("#cue-next").click();
    assert.equal((await snapshot(page,"paused-off-page")).groups,61);
    player=await listen(60);
    assert.equal(await first.evaluate(audio=>!audio.isConnected&&audio.paused&&!audio.hasAttribute("src")),true);
    assert.equal((await snapshot(page,"switched-page")).groups,60);
    const second=await player.elementHandle();retired.push(second);
    await player.evaluate(audio=>{audio.pause();audio.currentTime=0.8;});
    await page.locator("#cue-previous").click();
    assert.equal(await row(0).getByRole("button",{name:"Resume audition",exact:true}).count(),1);
    player=await listen(0);await player.evaluate(audio=>audio.pause());
    assert.ok(Math.abs(await player.evaluate(audio=>audio.currentTime)-0.6)<0.2,"Returning to the exact recording restores its position.");
    assert.equal(await second.evaluate(audio=>!audio.isConnected&&audio.paused&&!audio.hasAttribute("src")),true);
    // Cycling across all pages must never accumulate off-page cue history.
    for(let cycle=0;cycle<2;cycle++){
      for(const i of [60,120]){await page.locator("#cue-next").click();await listen(i);await snapshot(page,`cycle-${cycle}-${i}`);}
      await page.locator("#cue-previous").click();await page.locator("#cue-previous").click();await listen(0);await snapshot(page,`cycle-${cycle}-0`);
    }
    const stable=await page.locator(".cue-candidate audio").elementHandle();
    await stable.evaluate(audio=>{audio.__loads=0;audio.addEventListener("loadstart",()=>audio.__loads++);});
    const refresh=async()=>{
      view.revision++;view.basis_sha256=`lifetime-${view.revision}`;
      await page.locator("#refresh").evaluate(button=>button.click());
      await page.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");
    };
    await refresh();assert.equal(await stable.evaluate(audio=>audio.isConnected&&!audio.paused&&audio.__loads===0),true);await stable.dispose();
    await page.locator("#search").fill("hide-all-auditions");
    assert.equal((await snapshot(page,"hidden-by-search")).groups,1);
    await page.locator('#audition-playback [data-action="show"]').click();
    assert.equal(await page.locator(".cue-candidate audio").evaluate(audio=>audio===document.activeElement&&!audio.paused),true);
    // Positions are lightweight and bounded independently of visible row count.
    await page.locator(".cue-candidate audio").evaluate(audio=>audio.pause());
    for(let i=180;i<310;i++){
      await row(i).getByRole("button",{name:"Listen to audition",exact:true}).evaluate(button=>button.click());
      assert.equal(await page.locator(".cue-candidate audio").count(),1);
    }
    assert.equal(await row(0).getByRole("button",{name:"Listen to audition",exact:true}).count(),1,"The oldest position is evicted after 128 newer recordings.");
    assert.equal(await row(180).getByRole("button",{name:"Listen to audition",exact:true}).count(),1);
    assert.equal(await row(308).getByRole("button",{name:"Resume audition",exact:true}).count(),1);
    await snapshot(page,"history-budget");
    // Invalidating a saved preview drops its position even when it is off-page.
    await row(308).getByRole("button",{name:"Resume audition",exact:true}).evaluate(button=>button.click());
    player=page.locator(".cue-candidate audio");await player.evaluate(async audio=>{await audio.play();audio.pause();audio.currentTime=0.7;});
    await listen(0);await page.locator("#cue-next").click();
    const changed=view.cue_candidates.find(candidate=>candidate.task==="lifetime-task-308"),preview=changed.preview;
    changed.preview=null;await refresh();changed.preview=preview;await refresh();
    await page.locator("#cue-previous").click();
    assert.equal(await row(308).getByRole("button",{name:"Listen to audition",exact:true}).count(),1);
    // A failed preview releases its player; changing that preview permits a fresh
    // Listen action rather than retaining stale failure or playback state.
    changed.preview=preview+"-missing";await refresh();
    await row(308).getByRole("button",{name:"Listen to audition",exact:true}).evaluate(button=>button.click());
    await row(308).getByRole("button",{name:"Retry audition",exact:true}).waitFor();
    assert.equal(await page.locator(".cue-candidate audio").count(),0);
    changed.preview=preview;await refresh();
    assert.equal(await row(308).getByRole("button",{name:"Listen to audition",exact:true}).count(),1);
    await listen(0);
    await page.setViewportSize({width:360,height:800});
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
    if(artifacts)await page.locator("#audition-playback").screenshot({path:path.join(artifacts,"bounded-audition-mobile.png")});
    // Removal while hidden unloads the sole resident without starting a substitute.
    await page.locator("#search").fill("hide-all-auditions");
    const removed=await page.locator(".cue-candidate audio").elementHandle();retired.push(removed);
    view.cue_candidates=view.cue_candidates.filter(candidate=>candidate.task!=="lifetime-task-0");await refresh();
    assert.equal(await removed.evaluate(audio=>!audio.isConnected&&audio.paused&&!audio.hasAttribute("src")),true);
    assert.equal((await snapshot(page,"removed-while-hidden")).groups,0);
    await page.locator("#audition-context").filter({hasText:"exact recording changed"}).waitFor();
    assert.deepEqual(errors,[]);
    const report={schema:"reel.synthetic-audition-resources.v1",cues:180,candidates:310,position_limit:128,baseline,samples};
    if(artifacts)writeFileSync(path.join(artifacts,"audition-resources.json"),JSON.stringify(report,null,2));
    console.log("Audition resource budgets:",JSON.stringify({baseline,max_groups:Math.max(...samples.map(sample=>sample.groups)),max_players:Math.max(...samples.map(sample=>sample.players))}));
  }finally{for(const handle of retired)await handle.dispose();await page.close();}
}
