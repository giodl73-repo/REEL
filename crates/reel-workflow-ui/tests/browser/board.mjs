// Real guarded/snapshot host, synthetic artwork and bilingual test tones only.
import assert from "node:assert/strict";
import {spawn, execFileSync} from "node:child_process";
import {mkdtempSync, readFileSync, writeFileSync, mkdirSync, rmSync} from "node:fs";
import {tmpdir} from "node:os";
import path from "node:path";
import {createHash} from "node:crypto";
import {createInterface} from "node:readline";
import {chromium} from "playwright";
import {referenceValue, cueReferenceValue} from "../../src/board-references.mjs";
import {checkAuditionLifetime} from "./audition-lifetime.mjs";
import {checkFolioHandoff} from "./handoff.mjs";
import {checkSpokenHandoff} from "./spoken-handoff.mjs";

const binary=path.resolve(process.env.REEL_BOARD_BINARY ?? "../../../../target/workflow-ui/debug/reel-workflow-ui"+(process.platform==="win32"?".exe":""));
const example=path.join(path.dirname(binary),"examples","synthetic"+(process.platform==="win32"?".exe":""));
const temporary=mkdtempSync(path.join(tmpdir(),"reel-board-"));
const root=path.join(temporary,"sample");
execFileSync(example,["create",root]);
if(process.platform==="win32")execFileSync(example,["prepare-audition",root]);
const boardPath=path.join(root,"board.json");
const board=JSON.parse(readFileSync(boardPath));
// Test a missing declaration while retaining real selected picture/audio previews.
board.units[0].versions[0].preview=null;
// A second scene shares exact synthetic media while keeping its own identities.
board.scenes.push({id:"scene-2",title:"02 · Afterglow"});
const terrace=structuredClone(board.units[0]);
Object.assign(terrace,{id:"event-4",display_id:"C004",story_id:"story-02",semantic_id:"terrace",scene_id:"scene-2",title:"Café terrace"});
terrace.versions=terrace.versions.filter(v=>v.designation==="selected");
for(const span of terrace.spans)span.cue_id="cue-terrace";
board.units.push(terrace);
for(const original of [...board.cues]){
  const cue=structuredClone(original);
  Object.assign(cue,{id:"cue-terrace",semantic_id:"terrace",title:"Terrace test tone",text:original.language==="en"?"Café ambience. A synthetic test tone.":"Ambiente de café. Un tono de prueba sintético."});
  cue.markers[0].semantic_id="terrace";
  board.cues.push(cue);
}
const raw=JSON.stringify(board);writeFileSync(boardPath,raw);
const pin=createHash("sha256").update(raw).digest("hex");
const host=spawn(binary,[process.platform==="win32"?"serve":"serve-snapshot",boardPath,pin,"--max-seconds","300"],{stdio:["ignore","pipe","pipe"]});
let browser, page;
const artifacts=process.env.REEL_QA_ARTIFACTS;
if(artifacts)mkdirSync(artifacts,{recursive:true});
try {
  const url=await new Promise((resolve,reject)=>{
    const timer=setTimeout(()=>reject(new Error("Host startup timeout")),15000);
    const lines=createInterface({input:host.stdout});
    lines.once("line",line=>{clearTimeout(timer);try{resolve(JSON.parse(line).url);}catch{reject(new Error("Invalid host startup"));}});
    host.once("exit",()=>{clearTimeout(timer);reject(new Error("Host exited before startup"));});
    host.once("error",()=>{clearTimeout(timer);reject(new Error("Unable to start board host. Build the binary and synthetic example first."));});
  });
  browser=await chromium.launch({headless:true,...(process.env.REEL_BROWSER_PATH?{executablePath:process.env.REEL_BROWSER_PATH}:{})});
  page=await browser.newPage({viewport:{width:1440,height:1100},reducedMotion:"reduce"});
  const errors=[];page.on("pageerror",e=>errors.push(e.message));
  const refreshBoard=async()=>{
    await page.locator("#refresh").evaluate(button=>button.click());
    await page.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")!=="true");
  };

  await page.goto(url);
  await page.locator("#title").filter({hasText:board.title}).waitFor();
  await page.locator("#attention > summary").click();
  assert.match(await page.locator("#overview-scope").innerText(),/ES.*All scenes/);
  await page.locator("#storyboard img").first().waitFor();
  await page.waitForFunction(()=>[...document.querySelectorAll("#storyboard img")].some(i=>i.naturalWidth===640));
  await page.waitForFunction(()=>document.getElementById("audio").readyState>=1);
  assert.equal(await page.locator("#audio").evaluate(a=>a.paused),true);
  const isMetadata=response=>new URL(response.url()).pathname.endsWith("/state.json");
  const unchangedResponse=page.waitForResponse(isMetadata);await refreshBoard();
  const unchanged=await unchangedResponse;assert.equal(unchanged.status(),304);
  assert.equal(unchanged.headers().etag,unchanged.request().headers()["if-none-match"]);
  // A failed observation can reconnect via 304 without losing the accepted view.
  await page.route("**/state.json",route=>route.fulfill({status:503}),{times:1});
  await refreshBoard();assert.match(await page.locator("#connection").innerText(),/Disconnected/);
  const reconnectResponse=page.waitForResponse(isMetadata);await refreshBoard();
  assert.equal((await reconnectResponse).status(),304);assert.match(await page.locator("#connection").innerText(),/Connected|Snapshot view/);
  // A mismatched 304 cannot confirm a different observation; retry without a tag.
  await page.route("**/state.json",route=>route.fulfill({status:304,headers:{ETag:`"${"f".repeat(64)}"`}}),{times:1});
  await refreshBoard();assert.match(await page.locator("#connection").innerText(),/Disconnected/);
  const fullRetry=page.waitForResponse(isMetadata);await refreshBoard();
  const retried=await fullRetry;assert.equal(retried.status(),200);assert.equal(retried.request().headers()["if-none-match"],undefined);
  // A first-read 304 has no accepted body to reuse.
  const emptyViewer=await browser.newPage();emptyViewer.on("pageerror",error=>errors.push(error.message));
  await emptyViewer.route("**/state.json",route=>route.fulfill({status:304,headers:{ETag:unchanged.headers().etag}}),{times:1});
  await emptyViewer.goto(url);await emptyViewer.locator("#connection").filter({hasText:"Disconnected"}).waitFor();
  assert.equal(await emptyViewer.locator(".unit-card").count(),0);
  const firstRetry=emptyViewer.waitForResponse(isMetadata);await emptyViewer.locator("#refresh").click();
  const firstFull=await firstRetry;assert.equal(firstFull.status(),200);assert.equal(firstFull.request().headers()["if-none-match"],undefined);
  await emptyViewer.locator(".unit-card").first().waitFor();await emptyViewer.close();
  assert.equal(await page.locator(".cue-group").count(),0,"Never-opened cue sheet stays unmounted.");
  // First reveal uses the current filters, not an eagerly captured initial view.
  await page.locator("#search").fill("CAFE");
  assert.equal(await page.locator(".cue-group").count(),0);
  await page.locator("#cue-tab").click();
  assert.equal(await page.locator("#cue-sheet > .cue-group:not([hidden])").count(),1);
  await page.locator("#clear-search").click();await page.locator("#story-tab").click();
  await page.locator("#review-filter").selectOption("candidates");
  assert.equal(await page.locator("#start-review").isDisabled(),true);
  assert.equal(await page.locator("#attention-items .attention-item").count(),0);
  await page.locator("#review-filter").selectOption("missing");
  assert.equal(await page.locator("#attention-items .attention-item").count(),2);
  await page.locator("#review-filter").selectOption("all");
  const search=page.locator("#search");
  await search.fill("CAFE");
  assert.equal(await page.locator(".unit-card").count(),1);
  assert.match(await page.locator("#browse-results").innerText(),/1 of 4 cels.*1 of 2 cues/);
  assert.equal(await page.locator("#cue-sheet > .cue-group:not([hidden]) > .cue-row").count(),1);
  await search.fill("C004 terrace");assert.equal(await page.locator(".unit-card").count(),1);
  await search.fill("afterglow");assert.equal(await page.locator(".unit-card").count(),1);
  await search.fill("no such shot");
  assert.equal(await page.locator(".unit-card").count(),0);
  assert.match(await page.locator("#storyboard").innerText(),/No matching/);
  await page.locator("#clear-search").click();
  assert.equal(await search.evaluate(e=>document.activeElement===e),true);
  await page.locator("#collapse-scenes").click();
  await page.waitForFunction(()=>document.querySelectorAll(".unit-card").length===0);
  const collapsedGroup=await page.locator(".scene-group").first().elementHandle();

  await refreshBoard();

  assert.equal(await collapsedGroup.evaluate(group=>group.isConnected&&!group.open),true);
  await collapsedGroup.dispose();
  assert.equal(await page.locator(".unit-card").count(),0);
  // Search temporarily reveals collapsed matches; Escape restores collapsed scenes.
  await search.fill("cafe");assert.equal(await page.locator(".unit-card").count(),1);
  await search.press("Escape");assert.equal(await page.locator(".unit-card").count(),0);
  await page.locator("#expand-scenes").click();
  await page.waitForFunction(()=>document.querySelectorAll(".unit-card").length===4);
  await page.locator('[data-scene="scene-2"] > summary').focus();
  await page.keyboard.press("Enter");
  await page.waitForFunction(()=>document.querySelectorAll(".unit-card").length===3);
  await page.keyboard.press("Enter");
  await page.waitForFunction(()=>document.querySelectorAll(".unit-card").length===4);
  await page.locator("#card-size").selectOption("compact");
  const compactWidth=await page.locator(".unit-card").first().evaluate(e=>e.getBoundingClientRect().width);
  await page.locator("#card-size").selectOption("large");
  assert.ok(await page.locator(".unit-card").first().evaluate(e=>e.getBoundingClientRect().width)>compactWidth);
  await page.locator("#card-size").selectOption("comfortable");
  await page.locator("#scenes").getByRole("button",{name:"02 · Afterglow"}).click();
  assert.equal(await page.locator(".unit-card").count(),1);
  assert.equal(await page.locator("#cue-sheet > .cue-group:not([hidden]) > .cue-row").count(),1);
  await search.fill("harbor");assert.equal(await page.locator(".unit-card").count(),0);
  // Overview navigation must reveal targets hidden by both search and scene scope.
  await page.locator('[data-attention="version:event-1:v0"]').click();
  assert.equal(await search.inputValue(),"");
  assert.match(await page.locator("#review-position").innerText(),/1 of 2.*C001/);
  assert.equal(await page.locator("#review-previous").isDisabled(),true);
  await page.locator("#review-next").click();
  assert.match(await page.locator("#inspector").innerText(),/C003/);
  assert.match(await page.locator("#review-position").innerText(),/2 of 2.*C003/);
  assert.equal(await page.locator("#review-next").isDisabled(),true);
  await page.locator("#review-previous").click();
  assert.match(await page.locator("#inspector").innerText(),/Historical reference/);
  assert.equal(await page.locator("#story-tab").getAttribute("aria-selected"),"true");
  await page.locator('[data-attention="unit:event-3"]').click();
  assert.match(await page.locator("#inspector").innerText(),/C003/);
  assert.equal(await page.locator("#compare-versions").count(),0);
  await page.locator("#language").selectOption("en");
  assert.equal(await page.locator("#review-navigation").isVisible(),false);
  assert.match(await page.locator("#cue-clock").innerText(),/EN.*192,000 samples/);
  await page.waitForFunction(()=>document.getElementById("audio").readyState>=1);
  await page.locator("#audio").evaluate(a=>a.play());
  await page.waitForFunction(()=>document.getElementById("audio").currentTime>0.1);
  const playingSource=await page.locator("#audio").getAttribute("src");
  await search.fill("impossible-filter");
  assert.equal(await page.locator("#audio").evaluate(a=>a.paused),false);
  assert.equal(await page.locator("#audio").getAttribute("src"),playingSource);
  await search.press("Escape");
  await page.locator("#audio").evaluate(a=>a.pause());
  await page.locator("#story-tab").focus();await page.keyboard.press("ArrowRight");
  assert.equal(await page.locator("#cue-sheet").isVisible(),true);
  await page.keyboard.press("Home");
  assert.equal(await page.locator("#storyboard").isVisible(),true);
  const neighbor=await page.locator('[data-unit="event-2"]').elementHandle();
  const originalCard=await page.locator('[data-unit="event-1"]').elementHandle();
  await page.locator('[data-unit="event-1"] .card-title').click();
  assert.equal(await originalCard.evaluate(e=>e.isConnected),true);
  await page.getByRole("button",{name:"C001: v0 · previous, Historical reference"}).first().click();
  assert.equal(await originalCard.evaluate(e=>e.isConnected),true);
  assert.equal(await neighbor.evaluate(e=>e.isConnected),true);
  assert.equal(await page.evaluate(()=>document.activeElement.dataset.version),"v0");
  await originalCard.dispose();
  // A declared preview can still fail at request time without losing its asset.
  await page.route("**/media/cel1",route=>route.fulfill({status:404,body:"missing"}));
  await page.getByRole("button",{name:"C001: v1 · selected, Selected reference"}).first().click();
  assert.equal(await neighbor.evaluate(e=>e.isConnected),true);
  assert.equal(await page.evaluate(()=>document.activeElement.dataset.version),"v1");
  await neighbor.dispose();
  await page.waitForFunction(()=>{
    const card=[...document.querySelectorAll(".unit-card")].find(c=>c.dataset.unit==="event-1");
    return card?.querySelector("img")?.hidden===true;
  });
  assert.match(await page.locator("#inspector").innerText(),/Selected reference/);
  await page.unroute("**/media/cel1");
  const failedPreview=await page.locator('[data-unit="event-1"] img').elementHandle();
  await refreshBoard();
  await page.waitForFunction(img=>img.isConnected&&!img.hidden&&img.naturalWidth===640,failedPreview);
  await failedPreview.dispose();

  // Comparing does not change the inspected version, selection, or playback.
  const selectedSource=await page.locator("#audio").getAttribute("src");
  await page.locator("#compare-versions").click();
  assert.equal(await page.locator("#comparison").evaluate(e=>e.open),true);
  assert.equal(await page.locator("#compare-left").inputValue(),"v1");
  assert.equal(await page.locator("#compare-right").inputValue(),"v0");
  assert.match(await page.locator("#compare-right-detail").innerText(),/Historical reference.*Preview unavailable/s);
  assert.equal(await page.locator("#audio").getAttribute("src"),selectedSource);
  assert.equal(await page.locator("#audio").evaluate(a=>a.paused),true);
  await page.locator("#compare-left").selectOption("v0");
  assert.match(await page.locator("#compare-left-detail").innerText(),/Historical reference/);
  assert.match(await page.locator("#comparison-status").innerText(),/Both sides show the same version/);
  await page.evaluate(()=>Object.defineProperty(navigator,"clipboard",{configurable:true,value:{writeText:async()=>{throw new Error("clipboard denied");}}}));
  await page.getByRole("button",{name:"Copy comparison reference",exact:true}).click();
  const fallback=page.getByRole("textbox",{name:"Comparison reference",exact:true});
  const samePair=JSON.parse(await fallback.inputValue());
  assert.equal(samePair.schema,"reel.workflow-comparison-reference.v1");
  assert.equal(samePair.versions.a.id,"v0");assert.equal(samePair.versions.b.id,"v0");
  assert.equal(samePair.board_pin,pin);
  // Changing a side must replace a stale manual-copy fallback, too.
  await page.locator("#compare-left").selectOption("v1");
  assert.equal(await fallback.count(),0);
  await page.getByRole("button",{name:"Copy comparison reference",exact:true}).click();
  const changedPair=JSON.parse(await fallback.inputValue());
  assert.equal(changedPair.versions.a.id,"v1");assert.equal(changedPair.versions.b.id,"v0");
  await page.locator("#compare-left-detail").getByRole("button",{name:"Copy review reference",exact:true}).click();
  let reopenSingle=JSON.parse(await page.locator("#compare-left-detail").getByRole("textbox",{name:"Review reference",exact:true}).inputValue());
  let reopenPair=changedPair;
  await page.keyboard.press("Escape");
  await page.waitForFunction(()=>!document.getElementById("comparison").open);
  await page.waitForFunction(()=>document.activeElement?.id==="compare-versions");
  assert.match(await page.locator("#inspector > .pill").innerText(),/Selected reference/);
  if(process.platform==="win32"){
    await page.locator("#start-review").click();await page.locator("#review-next").click();
    assert.match(await page.locator("#review-position").innerText(),/2 of 2.*C003/);
    // Two viewers retain independent keyboard positions through real journal updates.
    const focusPage=await browser.newPage();
    focusPage.on("pageerror",error=>errors.push(error.message));
    await focusPage.goto(url);
    assert.equal(await focusPage.locator("#attention-items .attention-item").count(),0,"Unopened overview defers item DOM.");
    await focusPage.locator("#attention > summary").click();
    await focusPage.locator('#inspector .version-chip[data-version="v0"]').waitFor();
    await focusPage.locator('#inspector .version-chip[data-version="v0"]').focus();
    await page.locator('[data-unit="event-1"] .card-title').focus();

    const stablePreview=await focusPage.locator('[data-unit="event-2"] img').elementHandle();
    const stableInspector=await focusPage.locator("#inspector img").elementHandle();
    const stableVersion=await focusPage.locator('#inspector [data-version="v0"]').elementHandle();
    const stableTask=await focusPage.locator('[data-task="redraw-c002"]').elementHandle();
    const stableAttention=await focusPage.locator('[data-attention="unit:event-3"]').elementHandle();
    await focusPage.locator("#inspector details").evaluate(d=>d.open=true);
    await focusPage.waitForFunction(img=>img.naturalWidth===640,stablePreview);
    await focusPage.waitForFunction(img=>img.naturalWidth===640,stableInspector);
    let repeatedPreviewRequests=0;
    const countPreview=request=>{if(/\/media\/cel[12]$/.test(new URL(request.url()).pathname))repeatedPreviewRequests++;};
    focusPage.on("request",countPreview);
    execFileSync(example,["advance",root]);
    await page.getByRole("button",{name:/C002.*v2.*Unselected candidate/}).first().waitFor();
    await focusPage.getByRole("button",{name:/C002.*v2.*Unselected candidate/}).first().waitFor();
    assert.equal(await focusPage.locator('#inspector .version-chip[data-version="v0"]').evaluate(e=>e===document.activeElement),true);
    for(const handle of [stablePreview,stableInspector,stableVersion,stableTask,stableAttention])assert.equal(await handle.evaluate(e=>e.isConnected),true);
    assert.equal(await focusPage.locator("#inspector details").evaluate(d=>d.open),true);

    assert.equal(await page.locator('[data-unit="event-1"] .card-title').evaluate(e=>e===document.activeElement),true);
    await focusPage.locator('[data-unit="event-1"] .card-title').focus();
    assert.match(await page.locator("#review-position").innerText(),/3 of 3.*C003/);
    assert.match(await page.locator("#inspector").innerText(),/C003/);
    await search.fill("returned");assert.equal(await page.locator(".unit-card").count(),1);
    await page.getByRole("button",{name:/C002.*v2.*Unselected candidate/}).first().click();
    assert.match(await page.locator("#inspector").innerText(),/Unselected candidate/);
    assert.equal(JSON.parse(readFileSync(boardPath)).units[1].versions.length,1);
    await search.press("Escape");
    await page.locator("#attention-items").getByRole("button",{name:/C002.*v2.*Unselected candidate/}).click();
    assert.match(await page.locator("#review-position").innerText(),/2 of 3.*C002/);
    await page.locator("#review-compare").click();
    assert.match(await page.locator("#compare-right").inputValue(),/candidate-/);
    await page.keyboard.press("Escape");
    await page.waitForFunction(()=>document.activeElement?.id==="review-compare");
    if(artifacts)await page.screenshot({path:path.join(artifacts,"review-queue-desktop.png")});
    await page.setViewportSize({width:360,height:800});
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
    if(artifacts)await page.screenshot({path:path.join(artifacts,"review-queue-mobile.png")});
    await page.setViewportSize({width:1440,height:1100});
    const candidateSource=await page.locator("#audio").getAttribute("src");
    await page.locator("#audio").evaluate(a=>a.play());
    await page.locator("#compare-versions").click();
    assert.equal(await page.locator("#compare-left").inputValue(),"v1");
    const candidateId=await page.locator("#compare-right").inputValue();
    assert.match(candidateId,/candidate-/);
    assert.match(await page.locator("#compare-right-detail > .pill").innerText(),/Unselected candidate/);
    assert.equal(await page.locator("#audio").getAttribute("src"),candidateSource);
    assert.equal(await page.locator("#audio").evaluate(a=>a.paused),false);
    await page.waitForFunction(()=>[...document.querySelectorAll(".comparison-image img")].every(i=>i.naturalWidth===640));
    await page.evaluate(()=>Object.defineProperty(navigator,"clipboard",{configurable:true,value:{writeText:async text=>{window.__reviewReference=JSON.parse(text);}}}));
    await page.locator("#compare-right-detail").getByRole("button",{name:"Copy review reference",exact:true}).click();
    const reference=await page.evaluate(()=>window.__reviewReference);
    assert.equal(reference.language,"en");assert.equal(reference.version.id,candidateId);
    assert.equal(reference.semantic_id,"crossing");assert.equal(reference.version.designation,"candidate");
    await page.getByRole("button",{name:"Copy comparison reference",exact:true}).click();
    const pair=await page.evaluate(()=>window.__reviewReference);
    assert.equal(pair.schema,"reel.workflow-comparison-reference.v1");
    assert.equal(pair.board_pin,pin);assert.match(pair.basis_sha256,/^[a-f0-9]{64}$/);
    assert.equal(pair.language,"en");assert.equal(pair.cue_span.start_sample,96000);
    assert.equal(pair.versions.a.designation,"selected");
    assert.deepEqual(pair.versions.a.asset,board.units[1].versions[0].asset);
    assert.deepEqual(pair.versions.b,reference.version);
    reopenSingle=reference;reopenPair=pair;
    const privateKeys=value=>Object.entries(value).flatMap(([key,child])=>[key,...(child&&typeof child==="object"?privateKeys(child):[])]);
    assert.equal(privateKeys(pair).some(key=>/preview|path|journal|url/i.test(key)),false);
    const candidatePanel=await page.locator("#compare-right-detail img").elementHandle();
    // A real synthetic journal update must not silently replace comparison data.
    execFileSync(example,["retain",root]);
    await page.locator("#comparison-status").filter({hasText:"New observations"}).waitFor();
    await focusPage.locator("#tasks").getByText("Retention recorded",{exact:true}).waitFor();
    assert.equal(await focusPage.locator('[data-unit="event-1"] .card-title').evaluate(e=>e===document.activeElement),true);

    for(const handle of [stablePreview,stableInspector,stableVersion,stableTask,stableAttention]){assert.equal(await handle.evaluate(e=>e.isConnected),true);await handle.dispose();}
    assert.equal(repeatedPreviewRequests,0);focusPage.off("request",countPreview);
    await focusPage.close();
    assert.equal(await page.locator("#compare-right").inputValue(),candidateId);
    assert.equal(await candidatePanel.evaluate(e=>e.isConnected),true);await candidatePanel.dispose();
    await page.locator("#compare-right-detail").getByRole("button",{name:"Copy review reference",exact:true}).click();
    assert.deepEqual(await page.evaluate(()=>window.__reviewReference),reference);
    await page.getByRole("button",{name:"Copy comparison reference",exact:true}).click();
    assert.deepEqual(await page.evaluate(()=>window.__reviewReference),pair);
    if(artifacts)await page.screenshot({path:path.join(artifacts,"comparison-desktop.png")});
    await page.setViewportSize({width:360,height:800});
    assert.equal(await page.locator("#comparison").evaluate(e=>e.scrollWidth<=e.clientWidth),true);
    const columns=await page.locator(".comparison-grid").evaluate(e=>getComputedStyle(e).gridTemplateColumns.split(" ").length);
    assert.equal(columns,1);
    if(artifacts)await page.screenshot({path:path.join(artifacts,"comparison-mobile.png")});
    await page.locator("#compare-right-detail").scrollIntoViewIfNeeded();
    if(artifacts)await page.screenshot({path:path.join(artifacts,"comparison-mobile-candidate.png")});
    await page.locator("#close-comparison").click();
    await page.waitForFunction(()=>!document.getElementById("comparison").open);
    // The unchanged background inspector retained its opener through the observation.
    await page.waitForFunction(()=>document.activeElement?.id==="compare-versions");
    assert.match(await page.locator("#inspector > .pill").innerText(),/Unselected candidate/);
    await page.locator("#audio").evaluate(a=>a.pause());
    await page.setViewportSize({width:1440,height:1100});
  }
  const pasteReference=async(reference,viewer=page)=>{
    await viewer.locator("#open-reference").click();
    await viewer.locator("#reference-input").fill(typeof reference==="string"?reference:JSON.stringify(reference));
    // Native dialog.open becomes false before its queued close handler applies
    // navigation. Wait for that handler, not just the attribute, on success.
    await viewer.locator("#reference-dialog").evaluate(dialog=>{
      dialog.__referenceClosed=new Promise(resolve=>dialog.addEventListener("close",()=>resolve(),{once:true}));
    });
    await viewer.locator("#apply-reference").click();
    await viewer.locator("#reference-dialog").evaluate(dialog=>dialog.open?undefined:dialog.__referenceClosed);
  };
  await page.locator("#language").selectOption("es");
  await page.locator("#scenes").getByRole("button",{name:"02 · Afterglow"}).click();
  await search.fill("hidden-reference-target");
  const background=await page.evaluate(()=>({language:document.getElementById("language").value,search:document.getElementById("search").value,scene:document.querySelector("#scenes .active").dataset.scene,audio:document.getElementById("audio").getAttribute("src")}));
  await pasteReference(reopenPair);
  await page.waitForFunction(()=>document.getElementById("comparison").open);
  assert.equal(await page.locator("#compare-left").inputValue(),reopenPair.versions.a.id);
  assert.equal(await page.locator("#compare-right").inputValue(),reopenPair.versions.b.id);
  assert.match(await page.locator("#comparison-context").innerText(),/EN/);
  assert.equal(await page.locator("#language").inputValue(),"es");
  assert.equal(await page.locator("#audio").getAttribute("src"),background.audio);
  if(process.platform==="win32")assert.match(await page.locator("#comparison-status").innerText(),/original observation basis is unverified/);
  await page.evaluate(()=>Object.defineProperty(navigator,"clipboard",{configurable:true,value:{writeText:async text=>{window.__reviewReference=JSON.parse(text);}}}));
  await page.getByRole("button",{name:"Copy comparison reference",exact:true}).click();
  const reopenedPair=await page.evaluate(()=>window.__reviewReference);
  assert.deepEqual(reopenedPair.versions,reopenPair.versions);assert.equal(reopenedPair.board_pin,pin);
  if(process.platform==="win32")assert.notEqual(reopenedPair.basis_sha256,reopenPair.basis_sha256);
  await page.keyboard.press("Escape");
  await page.waitForFunction(()=>document.activeElement?.id==="open-reference");
  let unexpectedRequests=0;
  await page.route("https://example.invalid/**",route=>{unexpectedRequests++;return route.abort();});
  const rejectReference=async(reference,message)=>{
    await pasteReference(reference);
    await page.locator("#reference-error").filter({hasText:message}).waitFor();
    assert.equal(await page.locator("#reference-dialog").evaluate(e=>e.open),true);
    assert.deepEqual(await page.evaluate(()=>({language:document.getElementById("language").value,search:document.getElementById("search").value,scene:document.querySelector("#scenes .active").dataset.scene,audio:document.getElementById("audio").getAttribute("src")})),background);
    await page.locator("#cancel-reference").click();
    await page.waitForFunction(()=>!document.getElementById("reference-dialog").open);
  };
  await rejectReference("{invalid",/complete JSON/);
  await rejectReference(null,/not a REEL/);
  await rejectReference({...reopenPair,schema:"unknown-reference.v9"},/Unsupported/);
  await rejectReference({...reopenPair,project:"another-project"},/different project/);
  await rejectReference({...reopenPair,board_pin:"b".repeat(64)},/board pin/);
  await rejectReference({...reopenPair,unit_id:"absent-unit"},/missing or ambiguous/);
  await rejectReference({...reopenPair,language:"absent-language"},/language/);
  await rejectReference({...reopenPair,basis_sha256:[reopenPair.basis_sha256]},/not supported/);
  const changedAsset=structuredClone(reopenPair);changedAsset.versions.b.asset.sha256="c".repeat(64);
  await rejectReference(changedAsset,/exact asset/);
  const changedDesignation=structuredClone(reopenPair);changedDesignation.versions.a.designation="candidate";
  await rejectReference(changedDesignation,/designation has changed/);
  const changedClock=structuredClone(reopenPair);changedClock.cue_span.end_sample++;
  await rejectReference(changedClock,/clock context/);
  await rejectReference({...reopenPair,preview:"https://example.invalid/untrusted.png"},/Unsupported/);
  await rejectReference({...reopenSingle,review_target:"undeclared-target"},/not declared/);
  assert.equal(unexpectedRequests,0);
  await page.locator("#open-reference").click();
  await page.evaluate(()=>document.getElementById("reference-input").value=" ".repeat(32769));
  await page.locator("#apply-reference").click();
  await page.locator("#reference-error").filter({hasText:"too large"}).waitFor();
  await page.setViewportSize({width:360,height:800});
  assert.equal(await page.locator("#reference-dialog").evaluate(e=>e.scrollWidth<=e.clientWidth),true);
  if(artifacts)await page.screenshot({path:path.join(artifacts,"open-reference-mobile.png")});
  await page.keyboard.press("Escape");await page.waitForFunction(()=>document.activeElement?.id==="open-reference");
  await page.setViewportSize({width:1440,height:1100});
  await pasteReference(reopenSingle);
  await page.waitForFunction(()=>!document.getElementById("reference-dialog").open);
  await page.waitForFunction(()=>document.getElementById("language").value==="en");
  assert.equal(await search.inputValue(),"");
  assert.equal(await page.locator(`#inspector .version-chip.active`).getAttribute("data-version"),reopenSingle.version.id);
  assert.equal(await page.locator("#audio").evaluate(a=>a.paused),true);
  await page.locator("#inspector").getByRole("button",{name:"Copy review reference",exact:true}).click();
  assert.deepEqual(await page.evaluate(()=>window.__reviewReference),reopenSingle);
  const legacySingle=structuredClone(reopenSingle);delete legacySingle.unit_id;delete legacySingle.board_pin;
  await pasteReference(legacySingle);
  await page.waitForFunction(()=>!document.getElementById("reference-dialog").open);
  assert.equal(await page.locator("#inspector .version-chip.active").getAttribute("data-version"),reopenSingle.version.id);
  await page.locator("#scenes").getByRole("button",{name:"All scenes",exact:true}).click();
  if(artifacts)await page.screenshot({path:path.join(artifacts,"desktop.png"),fullPage:true});
  await page.setViewportSize({width:360,height:800});
  await page.evaluate(()=>window.scrollTo(0,0));
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  await page.locator("#card-size").selectOption("compact");
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  await page.locator("#card-size").selectOption("comfortable");
  if(artifacts)await page.screenshot({path:path.join(artifacts,"mobile.png"),fullPage:true});
  // Recording references use a real guarded returned WAV, with its own duration.
  await page.setViewportSize({width:1440,height:1100});
  await page.locator("#language").selectOption("es");
  await page.locator("#cue-tab").click();
  const selectedCopy=page.getByRole("button",{name:"Copy selected take reference",exact:true}).first();
  await selectedCopy.click();
  const selectedReference=await page.evaluate(()=>window.__reviewReference);
  assert.equal(selectedReference.schema,"reel.workflow-cue-reference.v1");
  assert.equal(selectedReference.selected_context.samples,144000);
  assert.equal(selectedReference.recording.designation,"selected");
  const coldCuePage=await browser.newPage();coldCuePage.on("pageerror",error=>errors.push(error.message));
  await coldCuePage.goto(url);await coldCuePage.locator("#open-reference:enabled").waitFor();
  await coldCuePage.locator("#language").selectOption("en");
  assert.equal(await coldCuePage.locator(".cue-group").count(),0);
  await pasteReference(selectedReference,coldCuePage);
  assert.equal(await coldCuePage.locator("#language").inputValue(),"es");
  assert.equal(await coldCuePage.locator("#cue-sheet").isVisible(),true);
  assert.equal(await coldCuePage.locator("#cue-sheet .cue-group:not([hidden])").count(),2);
  assert.equal(await coldCuePage.evaluate(()=>document.activeElement?.textContent),"Copy selected take reference");
  assert.equal(await coldCuePage.locator("#audio").evaluate(audio=>audio.paused),true);
  await coldCuePage.close();
  let auditionReference;
  if(process.platform==="win32"){
    execFileSync(example,["return-audition",root]);
    const audition=page.locator(".cue-candidate").filter({hasText:"Returned Spanish audition"});
    await audition.waitFor();
    await audition.getByRole("button",{name:"Listen to audition",exact:true}).click();
    const player=audition.locator("audio");
    await player.evaluate(a=>a.play());
    await page.waitForFunction(()=>document.querySelector(".cue-candidate audio").currentTime>0.1);
    assert.equal(await page.locator("#audio").evaluate(a=>a.paused),true);
    assert.equal(await player.evaluate(a=>a.duration),2);
    const retainedPlayer=await player.elementHandle();
    const auditionSource=await player.getAttribute("src");
    let auditionRequests=0;
    const countAudition=request=>{if(new URL(request.url()).pathname.endsWith(auditionSource))auditionRequests++;};
    page.on("request",countAudition);
    await player.evaluate(a=>{a.loop=true;a.__loads=0;a.addEventListener("loadstart",()=>a.__loads++);});
    // Real journal retention changes task metadata without replacing the audition.
    execFileSync(example,["retain-audition",root]);
    await page.locator("#tasks .task").filter({hasText:"record-opening-es"}).getByText("Retention recorded",{exact:true}).waitFor();
    assert.equal(await retainedPlayer.evaluate(a=>a.isConnected&&!a.paused),true);
    await search.fill("hide-all-recordings");
    assert.equal(await retainedPlayer.evaluate(a=>a.isConnected&&!a.paused),true);
    await page.locator("#audition-context").filter({hasText:"Outside current page or filters"}).waitFor();
    if(artifacts){
      await page.locator("#audition-playback").scrollIntoViewIfNeeded();
      await page.screenshot({path:path.join(artifacts,"audition-hidden-desktop.png")});
      await page.setViewportSize({width:360,height:800});
      await page.locator("#audition-playback").scrollIntoViewIfNeeded();
      await page.screenshot({path:path.join(artifacts,"audition-hidden-mobile.png")});
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
      await page.setViewportSize({width:1440,height:1100});
    }

    await page.locator('#audition-playback [data-action="toggle"]').click();
    assert.equal(await retainedPlayer.evaluate(a=>a.paused),true);
    // A looping two-second fixture may pause exactly at zero. Use a known
    // nonzero paused position to test preservation across navigation.
    await retainedPlayer.evaluate(a=>{a.currentTime=0.6;});
    const pausedAt=await retainedPlayer.evaluate(a=>a.currentTime);
    assert.ok(pausedAt>0);
    await page.locator("#scenes").getByRole("button",{name:"02 · Afterglow"}).click();
    assert.equal(await retainedPlayer.evaluate(a=>a.currentTime),pausedAt);
    await page.locator('#audition-playback [data-action="show"]').click();
    assert.equal(await search.inputValue(),"");
    assert.equal(await retainedPlayer.evaluate(a=>a===document.activeElement),true);
    assert.equal(await retainedPlayer.evaluate(a=>a.currentTime),pausedAt);
    await page.locator('#audition-playback [data-action="toggle"]').click();
    await page.waitForFunction(()=>!document.querySelector(".cue-candidate audio").paused);
    await page.locator("#story-tab").click();
    assert.equal(await retainedPlayer.evaluate(a=>!a.paused),true);
    assert.equal(await page.locator("#audition-playback").isVisible(),true);
    await page.locator('#audition-playback [data-action="show"]').click();
    assert.equal(await retainedPlayer.evaluate(a=>a.__loads),0);
    assert.equal(auditionRequests,0);page.off("request",countAudition);
    await retainedPlayer.dispose();

    await page.locator("#audio").evaluate(async a=>{await a.play();a.currentTime=1;});
    assert.equal(await player.evaluate(a=>a.paused),true);
    await page.locator("#audio").evaluate(a=>a.pause());
    await player.evaluate(a=>a.loop=false);
    await audition.getByRole("button",{name:"Copy audition reference"}).click();
    auditionReference=await page.evaluate(()=>window.__reviewReference);
    assert.deepEqual(auditionReference.selected_context,selectedReference.selected_context);
    assert.equal(auditionReference.recording.task,"record-opening-es");
    assert.equal(JSON.stringify(auditionReference).includes("preview"),false);
    assert.equal(JSON.stringify(auditionReference).includes("journal"),false);
    await search.fill("hide-all-recordings");
    await pasteReference(auditionReference);
    await page.waitForFunction(()=>document.activeElement?.textContent==="Copy audition reference");
    assert.equal(await search.inputValue(),"");
    assert.equal(await player.evaluate(a=>a.paused),true);
    assert.equal(await page.locator("#audio").evaluate(a=>a.currentTime),1);
    assert.equal(await page.locator("#audio").evaluate(a=>a.paused),true);
    assert.equal(await audition.locator("audio").evaluate(a=>a.paused),true);
    // Live rerender retains keyboard position on the exact recording copy control.
    const oldControl=await audition.getByRole("button",{name:"Copy audition reference"}).elementHandle();

    await refreshBoard();

    assert.equal(await oldControl.evaluate(b=>b.isConnected),true);await oldControl.dispose();
    assert.equal(await audition.getByRole("button",{name:"Copy audition reference"}).evaluate(b=>b===document.activeElement),true);
    const recordingBackground=await page.evaluate(()=>({language:document.getElementById("language").value,audio:document.getElementById("audio").getAttribute("src"),time:document.getElementById("audio").currentTime}));
    const rejectRecording=async ref=>{
      await pasteReference(ref);await page.locator("#reference-error").filter({hasText:/changed|absent|match|Unsupported|missing/}).waitFor();
      assert.deepEqual(await page.evaluate(()=>({language:document.getElementById("language").value,audio:document.getElementById("audio").getAttribute("src"),time:document.getElementById("audio").currentTime})),recordingBackground);
      await page.locator("#cancel-reference").click();
    };
    const mutated=structuredClone(auditionReference);mutated.recording.asset.sha256="d".repeat(64);await rejectRecording(mutated);
    await rejectRecording({...auditionReference,recording:{...auditionReference.recording,task:"wrong-watch"}});
    await rejectRecording({...auditionReference,selected_context:{...auditionReference.selected_context,samples:48000}});
    await rejectRecording({...auditionReference,cue:{...auditionReference.cue,language:"en"}});
    await rejectRecording({...auditionReference,preview:"https://example.invalid/audio.wav"});
    if(artifacts)await page.screenshot({path:path.join(artifacts,"recording-reference-desktop.png")});
    await page.setViewportSize({width:360,height:800});
    await pasteReference(auditionReference);await page.waitForFunction(()=>document.activeElement?.textContent==="Copy audition reference");
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
    if(artifacts)await page.screenshot({path:path.join(artifacts,"recording-reference-mobile.png")});
    const priorLanguagePlayer=await player.elementHandle();
    await player.evaluate(async a=>{a.loop=true;await a.play();});
    await page.locator("#language").selectOption("en");
    assert.equal(await priorLanguagePlayer.evaluate(a=>!a.isConnected&&a.paused&&!a.hasAttribute("src")),true);
    await page.locator("#audition-context").filter({hasText:"no longer available in this language"}).waitFor();
    await priorLanguagePlayer.dispose();

  }
  await page.locator("#language").selectOption("en");
  await pasteReference(selectedReference);
  await page.waitForFunction(()=>document.activeElement?.textContent==="Copy selected take reference");
  assert.equal(await page.locator("#language").inputValue(),"es");
  assert.match(await page.locator("#cue-clock").innerText(),/ES.*144,000 samples/);
  assert.equal(await page.locator("#audio").evaluate(a=>a.paused),true);
  await page.locator("#language").selectOption("en");
  // Fail observations after a real view is present: preserve the last exact view.
  await page.route("**/state.json",route=>route.fulfill({status:503,body:"unavailable"}));
  await refreshBoard();
  await page.locator("#connection").filter({hasText:"Disconnected"}).waitFor();
  assert.equal(await page.locator("#title").innerText(),board.title);
  await page.unroute("**/state.json");await refreshBoard();
  await page.locator("#connection:not(.warn)").waitFor();

  // Hold a real read while many manual refresh clicks arrive. The UI must issue
  // just one trailing read and retain header nodes/focus through both renders.
  const beforeBurst=await page.evaluate(()=>fetch("state.json").then(r=>r.json()));
  const stableLanguageOption=await page.locator('#language option[value="en"]').elementHandle();
  const stableSceneButton=await page.locator("#scenes button").first().elementHandle();
  const stableWorkspace=await page.locator("#workspace small").elementHandle();
  let releaseBurst,beginBurst;
  const burstGate=new Promise(resolve=>releaseBurst=resolve),burstStarted=new Promise(resolve=>beginBurst=resolve);
  let burstReads=0,burstActive=0,burstMaximum=0;
  await page.route("**/state.json",async route=>{
    const number=++burstReads;burstActive++;burstMaximum=Math.max(burstMaximum,burstActive);
    if(number===1){beginBurst();await burstGate;}
    await route.fulfill({json:{...beforeBurst,title:"Synthetic refreshed title",basis_sha256:"header-burst"}});burstActive--;
  });
  await page.locator("#refresh").evaluate(button=>button.click());await burstStarted;
  await page.locator("#language").focus();
  await page.evaluate(()=>{for(let i=0;i<20;i++)document.getElementById("refresh").click();});
  assert.equal(burstReads,1);assert.equal(await page.locator("#refresh").getAttribute("aria-busy"),"true");
  releaseBurst();await page.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");
  assert.equal(burstReads,2);assert.equal(burstMaximum,1);
  for(const handle of [stableLanguageOption,stableSceneButton,stableWorkspace]){assert.equal(await handle.evaluate(e=>e.isConnected),true);await handle.dispose();}
  assert.equal(await page.locator("#language").evaluate(select=>select===document.activeElement),true);
  assert.equal(await page.locator("#title").innerText(),"Synthetic refreshed title");
  await page.unroute("**/state.json");await refreshBoard();
  assert.equal(await page.locator("#title").innerText(),board.title);
  // Exercise attention states using the real host's sanitized metadata shape.
  const view=await page.evaluate(()=>fetch("state.json").then(r=>r.json()));
  if(view.revision>0){
    await page.route("**/state.json",route=>route.fulfill({json:{...view,revision:view.revision-1,basis_sha256:"stale-header",title:"Stale title"}}));
    await refreshBoard();assert.equal(await page.locator("#title").innerText(),board.title);
    await page.unroute("**/state.json");
  }
  await page.route("**/state.json",route=>route.fulfill({json:{...view,board_pin:"f".repeat(64),title:"Wrong source"}}));
  await refreshBoard();assert.equal(await page.locator("#title").innerText(),board.title);
  assert.match(await page.locator("#connection").innerText(),/Disconnected/);
  await page.unroute("**/state.json");await refreshBoard();

  view.cues.find(c=>c.language==="en").preview=null;
  view.tasks["redraw-c002"]={state:"needs-recovery",label:"Observation needs attention"};
  view.basis_sha256="attention-test";view.revision+=10;
  await page.route("**/state.json",route=>route.fulfill({json:view}));
  await refreshBoard();
  const cueItem=page.locator(`[data-attention="cue:${view.cues.find(c=>c.language==="en").id}"]`);
  await cueItem.waitFor();await cueItem.click();
  assert.equal(await page.locator("#cue-sheet").isVisible(),true);
  assert.equal(await page.locator("#audio").getAttribute("src"),null);
  assert.match(await page.locator("#audio-status").innerText(),/No preview declared/);
  await page.locator('[data-attention="task:redraw-c002"]').click();
  assert.equal(await page.evaluate(()=>document.activeElement.classList.contains("task")),true);
  await page.locator("#review-filter").selectOption("observations");
  assert.match(await page.locator("#review-position").innerText(),/1 of 1.*redraw-c002/);
  assert.equal(await page.locator("#review-previous").isDisabled(),true);
  assert.equal(await page.locator("#review-next").isDisabled(),true);
  await page.locator("#review-filter").selectOption("missing");
  assert.match(await page.locator("#review-position").innerText(),/Outside current queue/);
  // Re-rendering observations preserves keyboard position in the attention list.
  await cueItem.focus();view.basis_sha256="focus-test";view.revision++;
  view.units[0].versions[1].preview=null;
  await page.locator('[data-attention="version:event-1:v1"]').waitFor();
  assert.equal(await cueItem.evaluate(e=>document.activeElement===e),true);
  await page.locator("#review-filter").selectOption("observations");
  assert.match(await page.locator("#review-position").innerText(),/1 of 1.*redraw-c002/);
  view.observation_mode="snapshot";view.tasks["redraw-c002"]={state:"not-observed",label:"Not observed"};
  view.basis_sha256="snapshot-test";view.revision++;
  await refreshBoard();
  await page.locator("#overview-description").filter({hasText:"Snapshot; journals are not observed"}).waitFor();
  assert.equal(await page.locator('[data-attention="task:redraw-c002"]').count(),0);
  assert.match(await page.locator("#review-position").innerText(),/Outside current queue.*redraw-c002/);
  assert.equal(await page.locator("#review-next").isDisabled(),true);
  await page.locator("#review-filter").selectOption("observations");
  assert.equal(await page.locator("#start-review").isDisabled(),true);
  await page.locator("#exit-review").click();
  assert.equal(await page.locator("#review-navigation").isVisible(),false);
  assert.equal(await page.locator("#review-filter").evaluate(e=>e===document.activeElement),true);
  const referencedUnit=view.units.find(unit=>unit.id===reopenSingle.unit_id);
  referencedUnit.versions=referencedUnit.versions.filter(version=>version.id!==reopenSingle.version.id);
  view.basis_sha256="removed-reference-version";view.revision++;
  await page.waitForFunction(id=>![...document.querySelectorAll("#inspector .version-chip")].some(button=>button.dataset.version===id),reopenSingle.version.id);
  await pasteReference(reopenSingle);
  await page.locator("#reference-error").filter({hasText:"referenced version is absent"}).waitFor();
  await page.locator("#cancel-reference").click();
  const duplicate=structuredClone(referencedUnit);duplicate.id="ambiguous-unit-copy";
  view.units.push(duplicate);view.basis_sha256="ambiguous-reference-identity";view.revision++;
  await page.locator("#unit-count").filter({hasText:"5"}).waitFor();
  await pasteReference(legacySingle);
  await page.locator("#reference-error").filter({hasText:"missing or ambiguous"}).waitFor();
  await page.locator("#cancel-reference").click();
  await page.locator("#inspector").getByRole("button",{name:"Copy review reference",exact:true}).click();
  const currentReference=await page.evaluate(()=>window.__reviewReference);
  await pasteReference(currentReference);
  await page.waitForFunction(()=>!document.getElementById("reference-dialog").open);
  assert.equal(await page.locator(".unit-card.focused").getAttribute("data-unit"),currentReference.unit_id);
  // Sanitized observation changes must not substitute removed/ambiguous auditions.
  if(auditionReference){
    const candidate=view.cue_candidates.find(c=>c.task===auditionReference.recording.task);

    const applyObservation=async basis=>{
      view.basis_sha256=basis;view.revision++;

      await refreshBoard();
    };
    await page.locator("#language").selectOption("es");await page.locator("#cue-tab").click();
    await page.getByRole("button",{name:"Listen to audition",exact:true}).click();
    const auditionPlayer=page.locator(".cue-candidate audio");
    await auditionPlayer.evaluate(async a=>{a.loop=true;await a.play();a.currentTime=0.4;a.__loads=0;a.addEventListener("loadstart",()=>a.__loads++);});
    const originalPlayer=await auditionPlayer.elementHandle();
    await auditionPlayer.focus();
    candidate.label="Renamed audition";candidate.asset=Object.fromEntries(Object.entries(candidate.asset).reverse());
    await applyObservation("renamed-audition");
    assert.equal(await originalPlayer.evaluate(a=>a.isConnected&&!a.paused&&a===document.activeElement&&a.__loads===0),true);

    // New earlier results and a reordered list keep the same exact player.
    const earlier={...structuredClone(candidate),task:"earlier-synthetic-watch",label:"Earlier audition"};
    view.cue_candidates.unshift(earlier);await applyObservation("earlier-audition-inserted");
    assert.equal(await originalPlayer.evaluate(a=>a.isConnected&&!a.paused&&a.__loads===0),true);
    view.cue_candidates.reverse();await applyObservation("audition-order-changed");
    if(await page.evaluate(()=>!!Element.prototype.moveBefore))assert.equal(await originalPlayer.evaluate(a=>!a.paused&&a.__loads===0),true);
    else{await page.locator("#audition-context").filter({hasText:"order changed"}).waitFor();await originalPlayer.evaluate(a=>a.play());}
    view.cue_candidates=view.cue_candidates.filter(c=>c.task!==earlier.task);await applyObservation("earlier-audition-removed");
    // Updating selected context refreshes copied references without restarting the audition.
    const selectedCue=view.cues.find(c=>c.id==="cue-1"&&c.language==="es");
    selectedCue.samples++;await applyObservation("selected-clock-during-audition");
    assert.equal(await originalPlayer.evaluate(a=>a.isConnected&&!a.paused&&a.__loads===0),true);
    await page.getByRole("button",{name:"Copy audition reference"}).click();
    assert.equal((await page.evaluate(()=>window.__reviewReference)).selected_context.samples,144001);
    const preview=candidate.preview;candidate.preview=null;
    await auditionPlayer.focus();await applyObservation("missing-audition-preview");
    assert.equal(await originalPlayer.evaluate(a=>!a.isConnected&&a.paused&&!a.hasAttribute("src")),true);
    await page.locator("#audition-context").filter({hasText:"preview changed"}).waitFor();
    assert.equal(await page.locator("#audition-context").evaluate(e=>e===document.activeElement),true);
    assert.equal(await page.locator(".cue-candidate audio").count(),0);
    candidate.preview=preview;selectedCue.samples--;await applyObservation("restored-audition-preview");
    assert.equal(await auditionPlayer.count(),0);
    await page.getByRole("button",{name:"Listen to audition",exact:true}).click();
    const beforeReplacement=await auditionPlayer.elementHandle();
    await auditionPlayer.evaluate(async a=>{a.loop=true;await a.play();});
    const originalAsset=structuredClone(candidate.asset);
    candidate.asset={...candidate.asset,logical_id:"voice/synthetic-replacement"};
    await applyObservation("changed-exact-audition");
    assert.equal(await beforeReplacement.evaluate(a=>!a.isConnected&&a.paused&&!a.hasAttribute("src")),true);
    assert.equal(await auditionPlayer.count(),0);
    await page.locator("#audition-context").filter({hasText:"exact recording changed"}).waitFor();
    await beforeReplacement.dispose();await originalPlayer.dispose();
    candidate.asset=originalAsset;candidate.label="Returned Spanish audition";await applyObservation("restore-exact-audition");
    // A changed selected asset at the same preview URL must also stop the selected dock.
    const selectedTake=structuredClone(selectedCue.selected_take);
    await page.locator("#audio").evaluate(async a=>{await a.play();a.currentTime=1;});
    selectedCue.selected_take={...selectedCue.selected_take,logical_id:"voice/changed-selected"};
    await applyObservation("changed-selected-asset");
    assert.equal(await page.locator("#audio").evaluate(a=>a.paused&&a.currentTime===0),true);
    selectedCue.selected_take=selectedTake;await applyObservation("restored-selected-asset");
    await page.getByRole("button",{name:"Listen to audition",exact:true}).click();
    await auditionPlayer.evaluate(async a=>{a.loop=true;await a.play();});
    const ambiguousPlayer=await auditionPlayer.elementHandle();
    await page.getByRole("button",{name:"Copy audition reference"}).focus();
    view.cue_candidates.push(structuredClone(candidate));await applyObservation("ambiguous-audition");
    assert.equal(await ambiguousPlayer.evaluate(a=>!a.isConnected&&a.paused&&!a.hasAttribute("src")),true);
    assert.equal(await page.locator(".cue-candidate audio").count(),0);
    assert.equal(await page.getByRole("button",{name:"Copy audition reference"}).first().isDisabled(),true);
    assert.notEqual(await page.evaluate(()=>document.activeElement.tagName),"BODY");
    await ambiguousPlayer.dispose();

    await page.locator("#language").selectOption("es");await page.locator("#cue-tab").click();
    await page.waitForFunction(()=>document.querySelectorAll(".cue-candidate").length===2);
    await pasteReference(auditionReference);await page.locator("#reference-error").filter({hasText:"ambiguous"}).waitFor();await page.locator("#cancel-reference").click();
    view.cue_candidates=[];view.basis_sha256="removed-audition";view.revision++;
    await page.waitForFunction(()=>document.querySelectorAll(".cue-candidate").length===0);
    await pasteReference(auditionReference);await page.locator("#reference-error").filter({hasText:"absent"}).waitFor();await page.locator("#cancel-reference").click();
  }
  await pasteReference(selectedReference);await page.waitForFunction(()=>document.activeElement?.textContent==="Copy selected take reference");
  await page.evaluate(()=>Object.defineProperty(navigator,"clipboard",{configurable:true,value:{writeText:async()=>{throw new Error("Unavailable");}}}));
  await selectedCopy.click();
  assert.deepEqual(JSON.parse(await page.getByRole("textbox",{name:"Recording reference",exact:true}).inputValue()),selectedReference);
  view.cues.find(c=>c.id===selectedReference.cue.id&&c.language==="es").samples++;
  view.basis_sha256="changed-selected-clock";view.revision++;
  await page.waitForFunction(()=>document.getElementById("cue-clock").textContent.includes("144,001"));
  await pasteReference(selectedReference);await page.locator("#reference-error").filter({hasText:"selected clock context has changed"}).waitFor();await page.locator("#cancel-reference").click();

  const updateView=async basis=>{
    view.basis_sha256=basis;view.revision++;

    await refreshBoard();

  };
  await page.locator("#scenes").getByRole("button",{name:"All scenes",exact:true}).click();
  await page.locator("#story-tab").click();
  const terraceUnit=view.units.find(unit=>unit.id==="event-4");
  const terraceCard=await page.locator('[data-unit="event-4"]').elementHandle();
  terraceUnit.title="Updated terrace";terraceUnit.semantic_id="updated-terrace";terraceUnit.spans.find(span=>span.language==="es").start_sample=24000;
  await updateView("updated-card-navigation");
  assert.equal(await terraceCard.evaluate(card=>card.isConnected),true);await terraceCard.dispose();
  await page.locator('[data-unit="event-4"] .card-title').click();
  await page.waitForFunction(()=>document.getElementById("audio").currentTime===1);
  assert.match(await page.locator("#inspector").innerText(),/Updated terrace/);
  await page.evaluate(()=>Object.defineProperty(navigator,"clipboard",{configurable:true,value:{writeText:async text=>{window.__reviewReference=JSON.parse(text);}}}));
  await page.locator("#inspector").getByRole("button",{name:"Copy review reference",exact:true}).click();
  assert.equal((await page.evaluate(()=>window.__reviewReference)).semantic_id,"updated-terrace");
  const lineage=page.locator("#inspector details");await lineage.evaluate(d=>d.open=true);
  const inspectorImage=await page.locator("#inspector img").elementHandle();
  view.approvals=[{subject:terraceUnit.versions[0].asset,evidence:{logical_id:"synthetic/evidence",sha256:"e".repeat(64),bytes:42,media_type:"application/json"}}];
  await updateView("updated-inspector-evidence");
  assert.equal(await inspectorImage.evaluate(img=>img.isConnected),true);await inspectorImage.dispose();
  assert.equal(await lineage.evaluate(d=>d.open),true);
  assert.match(await lineage.innerText(),/exact subject, authority unverified/);

  const priorCardPreview=await page.locator('[data-unit="event-4"] img').elementHandle();
  const priorInspectorPreview=await page.locator("#inspector img").elementHandle();
  const sourceVersion=view.units.find(unit=>unit.id==="event-2").versions.find(version=>version.designation==="selected");
  const laterVersion={...structuredClone(sourceVersion),id:"later-candidate",label:"Later candidate",designation:"candidate",language:"es"};
  terraceUnit.versions.push(laterVersion);await updateView("later-picture-candidate");
  assert.equal(await priorCardPreview.evaluate(img=>img.isConnected),true);
  assert.equal(await priorInspectorPreview.evaluate(img=>img.isConnected),true);
  await page.locator("#inspector").getByRole("button",{name:/Later candidate, Unselected candidate/}).click();
  assert.equal(await priorCardPreview.evaluate(img=>img.isConnected),false);await priorCardPreview.dispose();
  assert.equal(await priorInspectorPreview.evaluate(img=>img.isConnected),false);await priorInspectorPreview.dispose();
  await page.locator("#inspector").getByRole("button",{name:"Copy review reference",exact:true}).click();
  const currentPicture=await page.evaluate(()=>window.__reviewReference);
  assert.equal(currentPicture.version.id,laterVersion.id);assert.deepEqual(currentPicture.version.asset,laterVersion.asset);
  assert.match(await lineage.innerText(),/No approval reference on this version/);
  assert.equal(await page.locator("#audio").evaluate(a=>a.currentTime),1);
  const taskRow=page.locator('[data-task="redraw-c002"]');await taskRow.evaluate(row=>row.tabIndex=-1);await taskRow.focus();
  const taskElement=await taskRow.elementHandle();
  view.tasks["redraw-c002"].label="Updated task observation";await updateView("updated-task-label");
  assert.equal(await taskElement.evaluate(row=>row.isConnected&&row===document.activeElement),true);await taskElement.dispose();
  assert.match(await taskRow.innerText(),/Updated task observation/);
  delete view.tasks["redraw-c002"];await updateView("removed-focused-task");
  assert.equal(await page.locator(".tasks-section h2").evaluate(heading=>heading===document.activeElement),true);

  // Compare committed pre-pagination rendering with the new bounded view using
  // the same sanitized synthetic metadata and real guarded preview routes.
  const large=await page.evaluate(()=>fetch("state.json").then(r=>r.json()));
  large.title="Synthetic 3,000-item board";large.tasks={};large.approvals=[];large.cue_candidates=[];
  large.scenes=[{id:"large-a",title:"Large scene A"},{id:"large-b",title:"Large scene B"}];
  const template=structuredClone(large.units.find(unit=>unit.versions.some(version=>version.designation==="selected")));
  template.versions=template.versions.filter(version=>version.designation==="selected");
  // Pick a declared preview that remains available in the synthetic host.
  for(const version of template.versions)version.preview=beforeBurst.units.find(unit=>unit.id==="event-2").versions.find(version=>version.designation==="selected").preview;
  template.versions[0].asset=beforeBurst.units.find(unit=>unit.id==="event-2").versions.find(version=>version.designation==="selected").asset;
  large.units=Array.from({length:3000},(_,i)=>({...structuredClone(template),id:`large-${i}`,display_id:`L${i+1}`,semantic_id:`large-event-${i}`,title:`Large item ${i}`,scene_id:i<1500?"large-a":"large-b"}));
  large.basis_sha256="large-board";large.revision++;
  const baselineCode=process.env.REEL_BENCHMARK_BASE?execFileSync("git",["show",`${process.env.REEL_BENCHMARK_BASE}:crates/reel-workflow-ui/src/board.js`],{cwd:path.resolve("../../../.."),encoding:"utf8"}):null;
  const measure=async baseline=>{
    const viewer=await browser.newPage({viewport:{width:1440,height:1100}});viewer.on("pageerror",error=>errors.push(error.message));
    await viewer.route("**/state.json",route=>route.fulfill({json:large}));
    if(baseline)await viewer.route("**/board.js",route=>route.fulfill({body:baselineCode,contentType:"application/javascript"}));
    const start=performance.now();await viewer.goto(url);
    await viewer.waitForFunction(expected=>document.querySelectorAll(".unit-card").length===expected,baseline?3000:60);
    return {viewer,metrics:{cards:await viewer.locator(".unit-card").count(),nodes:await viewer.locator("body *").count(),elapsed_ms:Math.round(performance.now()-start)}};
  };
  const baseline=baselineCode?await measure(true):null;if(baseline)await baseline.viewer.close();
  const bounded=await measure(false),scale=bounded.viewer;
  assert.equal(bounded.metrics.cards,60);if(baseline)assert.ok(bounded.metrics.nodes<baseline.metrics.nodes);
  await scale.locator("#board-page-status").filter({hasText:"Page 1 of 50"}).waitFor();
  await scale.locator("#audio").evaluate(async audio=>{audio.loop=true;await audio.play();audio.currentTime=1;});
  const scaleAudio=await scale.locator("#audio").getAttribute("src");
  await scale.locator("#board-next").click();
  assert.match(await scale.locator("#board-page-status").innerText(),/Items 61–120.*Page 2 of 50/);
  assert.equal(await scale.locator(".unit-card").count(),60);
  assert.equal(await scale.locator("#audio").evaluate(audio=>audio.paused),false);
  assert.equal(await scale.locator("#audio").getAttribute("src"),scaleAudio);
  await scale.locator("#search").fill("large-event-2999");
  assert.equal(await scale.locator(".unit-card").count(),1);assert.equal(await scale.locator("#board-pages").isVisible(),false);
  await scale.locator("#search").press("Escape");assert.equal(await scale.locator(".unit-card").count(),60);
  await scale.locator("#audio").evaluate(audio=>audio.pause());
  const target=large.units.at(-1),span=target.spans.find(span=>span.language==="es");
  const targetReference=referenceValue(target,target.versions[0],span,undefined,undefined,{data:large,pin,language:"es"});
  await scale.locator("#open-reference").click();await scale.locator("#reference-input").fill(JSON.stringify(targetReference));await scale.locator("#apply-reference").click();
  await scale.locator('[data-unit="large-2999"] .card-title').waitFor();
  assert.match(await scale.locator("#board-page-status").innerText(),/Page 25 of 25/);
  assert.equal(await scale.locator(".unit-card").count(),60);

  // Shrinking observations clamp the page and restore focus from hidden controls.
  const allLargeUnits=large.units;large.units=large.units.slice(0,1510);large.basis_sha256="shrunk-board";large.revision++;
  await scale.locator("#board-previous").focus();await scale.locator("#refresh").evaluate(button=>button.click());
  await scale.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");
  assert.equal(await scale.locator(".unit-card").count(),10);assert.equal(await scale.locator("#board-pages").isVisible(),false);
  assert.equal(await scale.locator("#story-tab").evaluate(tab=>tab===document.activeElement),true);
  large.units=allLargeUnits;
  // The card limit is global even when the board has many small scenes.
  large.scenes=Array.from({length:100},(_,i)=>({id:`partition-${i}`,title:`Partition ${i}`}));
  large.units.forEach((unit,i)=>unit.scene_id=`partition-${Math.floor(i/30)}`);large.basis_sha256="many-scenes";large.revision++;
  await scale.locator("#scenes").getByRole("button",{name:"All scenes",exact:true}).click();
  await scale.locator("#refresh").evaluate(button=>button.click());await scale.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");
  assert.equal(await scale.locator(".unit-card").count(),60);assert.equal(await scale.locator(".scene-group").count(),2);
  await scale.locator("#collapse-scenes").click();assert.equal(await scale.locator(".unit-card").count(),0);
  await scale.locator("#expand-scenes").click();assert.equal(await scale.locator(".unit-card").count(),60);
  await scale.setViewportSize({width:360,height:800});await scale.locator("#board-pages").scrollIntoViewIfNeeded();
  assert.equal(await scale.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  if(artifacts){await scale.screenshot({path:path.join(artifacts,"large-board-mobile.png")});writeFileSync(path.join(artifacts,"large-board-metrics.json"),JSON.stringify({baseline:baseline?.metrics,bounded:bounded.metrics},null,2));}
  console.log("Synthetic 3,000-item rendering:",JSON.stringify({baseline:baseline?.metrics,bounded:bounded.metrics}));
  await scale.close();
  // Cue paging uses intercepted sanitized metadata with real host audio routes.
  const cueView=structuredClone(beforeBurst),cueTemplate=cueView.cues.find(cue=>cue.language==="es"),cueScene=cueView.scenes[0];
  cueView.tasks={};cueView.approvals=[];cueView.scenes=[cueScene];
  cueView.cues=Array.from({length:130},(_,i)=>({...structuredClone(cueTemplate),id:`paged-cue-${i}`,title:`Paged cue ${i}`}));
  cueView.cues.push(structuredClone(beforeBurst.cues.find(cue=>cue.language==="en")));
  cueView.units=cueView.cues.filter(cue=>cue.language==="es").map((cue,i)=>({...structuredClone(beforeBurst.units[0]),id:`paged-unit-${i}`,display_id:`P${i}`,scene_id:cueScene.id,versions:beforeBurst.units[0].versions.filter(v=>v.designation==="selected"),spans:[{...beforeBurst.units[0].spans.find(s=>s.language==="es"),cue_id:cue.id}]}));
  cueView.cue_candidates=process.platform==="win32"?[{...structuredClone(beforeBurst.cue_candidates[0]),cue:{id:"paged-cue-0",language:"es"}}]:[];
  cueView.basis_sha256="paged-cues";cueView.revision++;
  const paged=await browser.newPage({viewport:{width:1440,height:1100}});paged.on("pageerror",error=>errors.push(error.message));
  await paged.route("**/state.json",route=>route.fulfill({json:cueView}));
  await paged.goto(url);await paged.locator("#open-reference:enabled").waitFor();await paged.locator("#cue-tab").click();
  const visibleCueCount=()=>paged.locator(".cue-group:not([hidden])").count();
  assert.equal(await visibleCueCount(),60);assert.match(await paged.locator("#cue-page-status").innerText(),/Cues 1–60 of 130.*Page 1 of 3/);
  let retainedAudition;
  if(process.platform==="win32"){
    await paged.getByRole("button",{name:"Listen to audition",exact:true}).click();
    retainedAudition=await paged.locator(".cue-candidate audio").elementHandle();
    await retainedAudition.evaluate(async audio=>{audio.loop=true;await audio.play();audio.__loads=0;audio.addEventListener("loadstart",()=>audio.__loads++);});
    await paged.waitForFunction(()=>document.querySelector(".cue-candidate audio").currentTime>0);
  }
  await paged.locator("#cue-next").click();
  assert.equal(await visibleCueCount(),60);assert.equal(await paged.locator(".cue-group").count(),process.platform==="win32"?61:60);
  assert.match(await paged.locator("#cue-page-status").innerText(),/Cues 61–120/);
  if(retainedAudition){
    assert.equal(await retainedAudition.evaluate(audio=>audio.isConnected&&!audio.paused&&audio.closest(".cue-group").hidden),true);
    await paged.locator('#audition-playback [data-action="show"]').click();
    assert.match(await paged.locator("#cue-page-status").innerText(),/Page 1 of 3/);
    assert.equal(await retainedAudition.evaluate(audio=>audio===document.activeElement&&!audio.paused&&audio.__loads===0),true);
    await paged.locator("#cue-next").click();
  }
  await paged.locator("#cue-next").click();assert.equal(await visibleCueCount(),10);
  assert.equal(await paged.locator("#cue-page-status").evaluate(status=>status===document.activeElement),true);
  await paged.locator("#story-tab").click();assert.equal(await paged.locator("#cue-pages").isVisible(),false);
  await paged.locator("#cue-tab").click();assert.match(await paged.locator("#cue-page-status").innerText(),/Page 3 of 3/);
  await paged.locator("#search").fill("paged-cue-129");assert.equal(await visibleCueCount(),1);assert.equal(await paged.locator("#cue-pages").isVisible(),false);
  await paged.locator("#clear-search").click();assert.match(await paged.locator("#cue-page-status").innerText(),/Page 1 of 3/);
  const lastCue=cueView.cues.find(cue=>cue.id==="paged-cue-129");
  await pasteReference(cueReferenceValue(lastCue,undefined,{data:cueView,pin}),paged);
  assert.match(await paged.locator("#cue-page-status").innerText(),/Page 3 of 3/);
  assert.equal(await paged.locator('[data-cue="paged-cue-129"]').isVisible(),true);
  assert.equal(await paged.evaluate(()=>document.activeElement?.textContent),"Copy selected take reference");
  if(retainedAudition){
    assert.equal(await retainedAudition.evaluate(audio=>audio.isConnected&&audio.paused&&audio.__loads===0),true);
    cueView.cue_candidates=[];cueView.basis_sha256="removed-off-page-audition";cueView.revision++;
    await paged.locator("#refresh").evaluate(button=>button.click());await paged.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");
    assert.equal(await retainedAudition.evaluate(audio=>!audio.isConnected&&audio.paused&&!audio.hasAttribute("src")),true);await retainedAudition.dispose();
    assert.equal(await paged.locator(".cue-group").count(),10);
  }
  await paged.locator("#audio").evaluate(async audio=>{audio.loop=true;await audio.play();audio.currentTime=1;});
  const pagedAudio=await paged.locator("#audio").getAttribute("src");
  await paged.locator("#cue-previous").click();await paged.locator("#cue-next").click();
  assert.equal(await paged.locator("#audio").evaluate(audio=>!audio.paused),true);
  assert.equal(await paged.locator("#audio").getAttribute("src"),pagedAudio);
  await paged.locator("#audio").evaluate(audio=>audio.pause());
  await paged.locator("#language").selectOption("en");assert.equal(await visibleCueCount(),1);
  assert.equal(await paged.locator("#cue-pages").isVisible(),false);
  await paged.locator("#language").selectOption("es");assert.match(await paged.locator("#cue-page-status").innerText(),/Page 1 of 3/);
  await paged.locator("#cue-next").click();await paged.locator("#scenes button").filter({hasText:cueScene.title}).click();
  assert.match(await paged.locator("#cue-page-status").innerText(),/Page 1 of 3/);
  await paged.locator("#scenes").getByRole("button",{name:"All scenes",exact:true}).click();
  lastCue.preview=null;cueView.basis_sha256="off-page-cue-attention";cueView.revision++;
  await paged.locator("#refresh").evaluate(button=>button.click());await paged.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");
  await paged.locator("#attention").evaluate(details=>details.open=true);
  await paged.locator('[data-attention="cue:paged-cue-129"]').click();
  assert.match(await paged.locator("#cue-page-status").innerText(),/Page 3 of 3/);
  assert.equal(await paged.locator('[data-cue="paged-cue-129"]').isVisible(),true);
  await paged.setViewportSize({width:360,height:800});await paged.locator("#cue-pages").scrollIntoViewIfNeeded();
  assert.equal(await paged.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  if(artifacts)await paged.screenshot({path:path.join(artifacts,"cue-pages-mobile.png")});
  cueView.cues=cueView.cues.slice(0,10);cueView.units=cueView.units.slice(0,10);cueView.basis_sha256="shrunk-cues";cueView.revision++;
  await paged.locator("#cue-previous").focus();await paged.locator("#refresh").evaluate(button=>button.click());
  await paged.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");
  assert.equal(await visibleCueCount(),10);assert.equal(await paged.locator("#cue-pages").isVisible(),false);
  assert.equal(await paged.locator("#cue-tab").evaluate(tab=>tab===document.activeElement),true);
  await paged.close();
  // Marker pages use the selected recording's sample clock, never an audition.
  const markerView=structuredClone(beforeBurst),markerCue=markerView.cues.find(cue=>cue.language==="es"),markerPreview=markerCue.preview;
  markerView.tasks={};markerView.cue_candidates=[];
  markerCue.markers=Array.from({length:130},(_,i)=>({semantic_id:`marker-${i}`,word:`Marker word ${i}`,sample:i*1000}));
  markerView.basis_sha256="marker-pages";markerView.revision++;
  const markerViewer=await browser.newPage({viewport:{width:1440,height:1100}});markerViewer.on("pageerror",error=>errors.push(error.message));
  await markerViewer.route("**/state.json",route=>route.fulfill({json:markerView}));
  await markerViewer.goto(url);await markerViewer.locator("#open-reference:enabled").waitFor();
  await markerViewer.waitForFunction(()=>document.getElementById("audio").readyState>=1);
  assert.equal(await markerViewer.locator("#markers button").count(),60);
  assert.match(await markerViewer.locator("#marker-page-status").innerText(),/Markers 1–60 of 130.*Page 1 of 3/);
  const stableMarker=await markerViewer.locator('#markers button[title="marker-0"]').elementHandle();
  await stableMarker.focus();
  const refreshMarkers=async()=>{await markerViewer.locator("#refresh").evaluate(button=>button.click());await markerViewer.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");};
  await refreshMarkers();assert.equal(await stableMarker.evaluate(button=>button.isConnected&&button===document.activeElement),true);await stableMarker.dispose();
  await markerViewer.locator("#audio").evaluate(async audio=>{audio.loop=true;await audio.play();audio.currentTime=1;});
  const markerAudio=await markerViewer.locator("#audio").getAttribute("src");
  await markerViewer.locator("#marker-next").click();
  assert.equal(await markerViewer.locator("#audio").evaluate(audio=>!audio.paused),true);
  assert.equal(await markerViewer.locator("#audio").getAttribute("src"),markerAudio);
  await markerViewer.locator("#audio").evaluate(audio=>{audio.pause();audio.currentTime=4;audio.dispatchEvent(new Event("timeupdate"));});
  // Browse away from sample 96,000, then reveal it without seeking or playing.
  await markerViewer.locator("#marker-previous").click();await markerViewer.locator("#marker-current").click();
  assert.match(await markerViewer.locator("#marker-page-status").innerText(),/Page 2 of 3/);
  assert.equal(await markerViewer.evaluate(()=>document.activeElement?.dataset.sample),"96000");
  assert.equal(await markerViewer.locator("#audio").evaluate(audio=>audio.paused&&audio.currentTime===4),true);
  await markerViewer.locator("#marker-next").click();assert.equal(await markerViewer.locator("#markers button").count(),10);
  assert.equal(await markerViewer.locator("#marker-page-status").evaluate(status=>status===document.activeElement),true);
  const updatedMarker=await markerViewer.locator('#markers button[title="marker-121"]').elementHandle();
  await updatedMarker.click();assert.ok(Math.abs(await markerViewer.locator("#audio").evaluate(audio=>audio.currentTime)-121000/24000)<.001);
  markerCue.markers[121].sample=120500;markerCue.markers[121].word="Updated marker word";markerView.basis_sha256="updated-marker";markerView.revision++;
  await refreshMarkers();assert.equal(await updatedMarker.evaluate(button=>button.isConnected&&button===document.activeElement),true);
  assert.match(await updatedMarker.innerText(),/Updated marker word/);
  await updatedMarker.click();assert.ok(Math.abs(await markerViewer.locator("#audio").evaluate(audio=>audio.currentTime)-120500/24000)<.001);
  assert.equal(await markerViewer.locator("#audio").evaluate(audio=>audio.paused),true);
  markerCue.sample_rate=48000;markerCue.samples=288000;markerView.basis_sha256="updated-marker-clock";markerView.revision++;
  await refreshMarkers();await markerViewer.waitForFunction(()=>document.getElementById("audio").readyState>=1);
  assert.equal(await updatedMarker.evaluate(button=>button.isConnected&&button===document.activeElement),true);
  assert.equal(await markerViewer.locator("#audio").evaluate(audio=>audio.paused&&audio.currentTime===0),true);
  await updatedMarker.click();assert.ok(Math.abs(await markerViewer.locator("#audio").evaluate(audio=>audio.currentTime)-120500/48000)<.001);
  assert.match(await updatedMarker.innerText(),/00:02.51/);await updatedMarker.dispose();
  markerCue.preview=null;markerView.basis_sha256="no-marker-preview";markerView.revision++;
  await refreshMarkers();assert.equal(await markerViewer.locator("#markers button:enabled").count(),0);
  assert.equal(await markerViewer.locator("#marker-page-status").evaluate(status=>status===document.activeElement),true);
  markerCue.preview=markerPreview;markerView.basis_sha256="restored-marker-preview";markerView.revision++;await refreshMarkers();
  await markerViewer.setViewportSize({width:360,height:800});await markerViewer.locator("#marker-pages").scrollIntoViewIfNeeded();
  assert.equal(await markerViewer.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  if(artifacts)await markerViewer.screenshot({path:path.join(artifacts,"marker-pages-mobile.png")});
  markerCue.markers=markerCue.markers.slice(0,10);markerView.basis_sha256="shrunk-markers";markerView.revision++;
  await markerViewer.locator("#marker-previous").focus();await refreshMarkers();
  assert.equal(await markerViewer.locator("#markers button").count(),10);assert.equal(await markerViewer.locator("#marker-pages").isVisible(),false);
  assert.equal(await markerViewer.locator("#audio").evaluate(audio=>audio===document.activeElement),true);
  await markerViewer.locator("#language").selectOption("en");assert.equal(await markerViewer.locator("#markers button").count(),2);
  assert.match(await markerViewer.locator("#markers").innerText(),/First signal/);
  await markerViewer.close();
  // The full review queue remains available while its overview DOM is paged.
  const attentionView=structuredClone(beforeBurst);attentionView.tasks={};attentionView.cue_candidates=[];
  attentionView.units=Array.from({length:130},(_,i)=>({...structuredClone(template),id:`attention-${i}`,display_id:`A${i}`,title:`Attention item ${i}`,
    versions:[...structuredClone(template.versions),{...structuredClone(template.versions[0]),id:"candidate",label:`Candidate ${i}`,designation:"candidate"}]}));
  attentionView.basis_sha256="attention-pages";attentionView.revision++;
  const overview=await browser.newPage({viewport:{width:1440,height:1100}});overview.on("pageerror",error=>errors.push(error.message));
  await overview.route("**/state.json",route=>route.fulfill({json:attentionView}));
  const refreshOverview=async()=>{attentionView.revision++;attentionView.basis_sha256=`attention-${attentionView.revision}`;await overview.locator("#refresh").evaluate(button=>button.click());await overview.waitForFunction(()=>document.getElementById("refresh").getAttribute("aria-busy")==="false");};
  await overview.goto(url);await overview.locator("#open-reference:enabled").waitFor();
  assert.equal(await overview.locator(".attention-item").count(),0);
  assert.match(await overview.locator("#start-review").innerText(),/130/);
  await overview.locator("#start-review").click();
  assert.match(await overview.locator("#review-position").innerText(),/1 of 130.*A0/);
  assert.equal(await overview.locator(".attention-item").count(),0,"Queue navigation does not mount a closed overview.");
  await overview.locator("#attention > summary").click();await overview.locator(".attention-item").first().waitFor();
  assert.equal(await overview.locator(".attention-item").count(),60);
  assert.match(await overview.locator("#attention-page-status").innerText(),/Items 1–60 of 130.*Page 1 of 3/);
  await overview.waitForFunction(()=>document.getElementById("audio").readyState>=1);
  await overview.locator("#audio").evaluate(audio=>audio.currentTime=1.3);
  const overviewClock=await overview.locator("#audio").evaluate(audio=>({time:audio.currentTime,paused:audio.paused,src:audio.currentSrc}));
  await overview.locator('#attention-pages [data-action="next"]').click();
  assert.equal(await overview.locator(".attention-item").count(),60);
  assert.deepEqual(await overview.locator("#audio").evaluate(audio=>({time:audio.currentTime,paused:audio.paused,src:audio.currentSrc})),overviewClock);
  await overview.locator('[data-attention="version:attention-119:candidate"]').click();
  assert.match(await overview.locator("#review-position").innerText(),/120 of 130.*A119/);
  await overview.locator("#review-next").click();
  assert.match(await overview.locator("#review-position").innerText(),/121 of 130.*A120/);
  assert.match(await overview.locator("#attention-page-status").innerText(),/Page 3 of 3/);
  assert.equal(await overview.locator(".attention-item").count(),10);
  assert.match(await overview.locator("#inspector").innerText(),/Candidate 120/);
  await overview.locator("#review-previous").click();assert.match(await overview.locator("#attention-page-status").innerText(),/Page 2 of 3/);
  await overview.locator('#attention-pages [data-action="next"]').click();
  assert.equal(await overview.locator("#attention-page-status").evaluate(status=>status===document.activeElement),true);
  await overview.locator("#language").selectOption("en");assert.match(await overview.locator("#attention-page-status").innerText(),/Page 1 of 3/);
  await overview.locator("#review-filter").selectOption("observations");assert.equal(await overview.locator(".attention-item").count(),0);
  assert.equal(await overview.locator("#attention-pages").isVisible(),false);
  await overview.locator("#review-filter").selectOption("candidates");
  await overview.locator('#attention-pages [data-action="next"]').click();
  const attentionButton=await overview.locator('[data-attention="version:attention-65:candidate"]').elementHandle();
  await attentionButton.focus();attentionView.units[65].versions[1].label="Updated candidate";await refreshOverview();
  assert.equal(await attentionButton.evaluate(button=>button.isConnected&&button===document.activeElement),true);
  assert.match(await attentionButton.innerText(),/Updated candidate/);
  await attentionButton.click();
  assert.match(await overview.locator("#inspector").innerText(),/Updated candidate/);
  await overview.locator("#exit-review").click();await attentionButton.focus();
  attentionView.units.push(...attentionView.units.splice(65,1));await refreshOverview();
  assert.equal(await attentionButton.evaluate(button=>button.isConnected&&button===document.activeElement),true);
  assert.match(await overview.locator("#attention-page-status").innerText(),/Page 3 of 3/);
  attentionView.units=attentionView.units.slice(0,10);await refreshOverview();
  assert.equal(await overview.locator(".attention-item").count(),10);
  assert.equal(await overview.locator("#attention-summary").evaluate(summary=>summary===document.activeElement),true);
  await attentionButton.dispose();
  attentionView.units=Array.from({length:130},(_,i)=>({...structuredClone(attentionView.units[0]),id:`mobile-${i}`,display_id:`M${i}`}));await refreshOverview();
  await overview.setViewportSize({width:360,height:800});
  await overview.locator('#attention-pages [data-action="next"]').click();
  assert.equal(await overview.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
  if(artifacts)await overview.locator("#attention-pages").screenshot({path:path.join(artifacts,"attention-pages-mobile.png")});
  await overview.close();
  await checkAuditionLifetime({browser,url,template:beforeBurst,artifacts});
  await checkFolioHandoff({browser,url});
  await checkSpokenHandoff({browser,binary,root,template:raw});
  assert.deepEqual(errors,[]);
  assert.equal(readFileSync(boardPath,"utf8"),raw);
  console.log("PASS: 60-cue paging, off-page audition retention/retirement and reference/overview reveal, serialized/coalesced refresh, stable headers, stale/pin refusal, 60-card global paging, off-page reference reveal, targeted card/inspector/activity updates, exact preview retention, current-data navigation, focused task removal, audition continuity through live retention/search/scenes/tabs, exact recording retirement, hidden-playback controls, selected-clock invalidation, selected/returned recording references, independent audition clock, removed/ambiguous audition refusal, recording clipboard fallback, exact reference reopening, mismatch/ambiguity refusal, imported language and clock context, reference clipboard fallback, filtered review queue, stable queue identity, queue comparison, queue removal/language reset, version comparison, frozen review references, mobile comparison, multi-scene search, density, collapsed scenes, playback, desktop/mobile, candidates, reconnect, focus, immutable board");
} catch(error) {
  if(artifacts&&page){
    await page.screenshot({path:path.join(artifacts,"failure.png"),fullPage:true}).catch(()=>{});
    console.error(await page.evaluate(()=>({connection:document.getElementById("connection").textContent,language:document.getElementById("language").value,candidates:document.querySelectorAll(".cue-candidate").length,referenceError:document.getElementById("reference-error").textContent})).catch(()=>"Page unavailable"));
  }
  throw error;
} finally {
  await browser?.close();
  if(host.pid&&host.exitCode===null){const exited=new Promise(resolve=>host.once("exit",resolve));host.kill();await exited;}
  rmSync(temporary,{recursive:true,force:true,maxRetries:5,retryDelay:200});
}
