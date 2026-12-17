import {referenceValue as buildVersionReference, recordingKey, comparisonReferenceValue, matchReference as resolveReference} from "./board-references.mjs";
import {searchable, createViewIndexCache, boardPage} from "./board-index.mjs";
import {createCueSheet} from "./board-cues.mjs";
import {createRefreshQueue, observationChange} from "./board-observer.mjs";
"use strict";
(() => {
  const $ = id => document.getElementById(id);
  const state = {data:null, language:null, scene:null, unit:null, versions:new Map(), cue:null, page:0, pageTarget:undefined, board:null, poll:null, query:[], collapsed:new Set(), searchCollapsed:new Set(), index:null};
  const audio = $("audio");
  const cards = new Map(),cardParts=new WeakMap(),sceneGroups=new Map(),taskRows=new Map(),attentionButtons=new Map();
  let inspectorSignature=null,inspectorIdentity=null,inspectorPreviewKey=null;
  let comparison = null;
  let attentionItems = [];
  let review = null;
  let pendingReference = null;
  let pendingSeek = null;
  let selectedPlayback = null;
  const languageOptions=new Map(),sceneButtons=new Map();
  let workspaceParts=null;
  const node = (tag, cls, text) => {const n=document.createElement(tag);if(cls)n.className=cls;if(text!==undefined)n.textContent=text;return n;};
  const setText=(element,value)=>{const text=String(value??"");if(element.textContent!==text)element.textContent=text;};
  function reconcile(parent,desired) {
    const keep=new Set(desired);for(const child of [...parent.children])if(!keep.has(child))child.remove();
    let cursor=parent.firstElementChild;
    for(const child of desired){if(child===cursor){cursor=cursor.nextElementSibling;continue;}
      if(child.parentNode===parent&&parent.moveBefore)parent.moveBefore(child,cursor);else parent.insertBefore(child,cursor);
    }
  }
  const clock = seconds => `${String(Math.floor(seconds/60)).padStart(2,"0")}:${(seconds%60).toFixed(2).padStart(5,"0")}`;
  const versions = unit => unit.versions.filter(v=>!v.language || v.language===state.language);
  function chosen(unit) {
    const visible = versions(unit);
    return visible.find(version => version.id === state.versions.get(unit.id))
      ?? visible.findLast(version => version.designation === "selected")
      ?? visible.at(-1);
  }
  const activeCue = () => state.index?.cueById.get(state.cue);
  const unitName = () => ({comic:"page", spoken:"chapter"})[state.data.format] ?? "cel";
  const designation = v => v.designation==="candidate"?"Unselected candidate":v.designation==="selected"?"Selected reference":"Historical reference";
  const exactSubject = (a,b) => !!a && !!b && a.logical_id===b.logical_id && a.sha256===b.sha256 && a.bytes===b.bytes && a.media_type===b.media_type;
  const viewIndex=createViewIndexCache();
  const matches = text => state.query.every(term=>text.includes(term));
  function indexView() {state.index=viewIndex(state.data,state.language);}
  const filteredUnits = scene => (state.index.sceneUnits.get(scene.id)||[]).filter(u=>matches(state.index.unitSearch.get(u.id)));
  const filteredCues = () => state.index.cues.filter(c=>(!state.scene||state.index.sceneCues.get(state.scene)?.has(c.id))&&matches(state.index.cueSearch.get(c.id)));
  function renderBrowseStatus() {
    const units=state.data.scenes.filter(s=>!state.scene||s.id===state.scene).reduce((count,scene)=>count+filteredUnits(scene).length,0);
    $("browse-results").textContent=`${units} of ${state.index.units.length} ${unitName()}${state.index.units.length===1?"":"s"} · ${filteredCues().length} of ${state.index.cues.length} cues · ${state.scene?state.data.scenes.find(s=>s.id===state.scene)?.title:"All scenes"}`;
    $("clear-search").hidden=!$("search").value;
  }
  function applySearch() {
    state.page=0;
    state.query=searchable([$("search").value]).split(/\s+/).filter(Boolean);
    state.searchCollapsed.clear();
    renderGrid();renderCues();renderBrowseStatus();
  }
  function image(version, cls) {
    const holder=node("div",cls||"preview-button");
    const empty=node("div","preview-empty");empty.append(node("b","",version?"◇":"＋"),node("span","",version?"Preview unavailable":"Awaiting artwork"));holder.append(empty);
    if(version?.preview){const img=node("img");img.loading="lazy";img.alt=`${version.label} preview`;img.src=version.preview;img.addEventListener("load",()=>empty.hidden=true);img.addEventListener("error",()=>{img.hidden=true;empty.hidden=false;});holder.append(img);}
    return holder;
  }
  function versionButtons(unit) {
    const unitId=unit.id;
    const strip=node("div","version-strip");
    for(const version of versions(unit)){
      const versionId=version.id;
      const button=node("button",`version-chip${chosen(unit)?.id===version.id?" active":""}`,version.label);
      button.dataset.version=version.id;button.setAttribute("aria-label",`${unit.display_id}: ${version.label}, ${designation(version)}`);
      button.addEventListener("click",()=>{
        const current=state.index.unitById.get(unitId);if(!current||!versions(current).some(v=>v.id===versionId))return;
        const inspector=$("inspector").contains(button),focused=document.activeElement===button;
        state.versions.set(unitId,versionId);state.unit=unitId;
        if(cards.has(current.id))unitCard(current);
        focusCards();renderInspector();highlight();
        if(focused){const root=inspector?$("inspector"):cards.get(unitId);[...root.querySelectorAll(".version-chip")].find(b=>b.dataset.version===versionId)?.focus({preventScroll:true});}
      });strip.append(button);
    }
    return strip;
  }
  function focusCards() {
    for(const [id,card] of cards)card.classList.toggle("focused",id===state.unit);
  }
  function selectUnit(unit) {
    state.unit=unit.id;focusCards();renderInspector();
    const span=unit.spans.find(s=>s.language===state.language);
    if(span){setCue(span.cue_id);seekCue(span.start_sample);}
  }
  function unitCard(unit) {
    const unitId=unit.id;
    let card=cards.get(unit.id),parts=card&&cardParts.get(card);
    if(!card){
      card=node("article","unit-card");card.dataset.unit=unit.id;
      const body=node("div","card-body"),title=node("button","card-title"),id=node("strong"),name=node("span");
      title.append(id,name);title.addEventListener("click",()=>{const current=state.index.unitById.get(unitId);if(current)selectUnit(current);});
      const meta=node("div","card-meta"),story=node("span"),task=node("span");meta.append(story,task);body.append(title,meta);card.append(body);
      parts={body,id,name,story,task};cards.set(unit.id,card);cardParts.set(card,parts);
    }
    const version=chosen(unit),visible=versions(unit);
    if(state.data.format!=="spoken"){
      const key=JSON.stringify([version?.asset,version?.preview]);
      if(key!==parts.previewKey){
        const preview=image(version);preview.setAttribute("role","button");preview.tabIndex=0;
        const inspect=()=>{const current=state.index.unitById.get(unitId);if(current)selectUnit(current);};
        preview.addEventListener("click",inspect);preview.addEventListener("keydown",e=>{if(e.key==="Enter"||e.key===" "){e.preventDefault();inspect();}});
        parts.badge=node("span");preview.append(parts.badge);
        if(parts.preview)parts.preview.replaceWith(preview);else card.insertBefore(preview,parts.body);
        parts.preview=preview;parts.previewKey=key;
      }
      const label=`Inspect ${unit.display_id}: ${unit.title}`;if(parts.preview.getAttribute("aria-label")!==label)parts.preview.setAttribute("aria-label",label);
      const badgeClass=`preview-badge ${version?.designation||"waiting"}`;if(parts.badge.className!==badgeClass)parts.badge.className=badgeClass;setText(parts.badge,version?designation(version):"Planned");
      const img=parts.preview.querySelector("img");if(img&&img.alt!==`${version.label} preview`)img.alt=`${version.label} preview`;
    }else if(parts.preview){parts.preview.remove();parts.preview=null;parts.previewKey=null;}
    setText(parts.id,unit.display_id);setText(parts.name,unit.title);setText(parts.story,unit.story_id);
    setText(parts.task,state.data.tasks[unit.task]?.label||`${visible.length} version${visible.length===1?"":"s"}`);
    const key=JSON.stringify([state.language,unit.display_id,visible.map(v=>[v.id,v.label,v.designation]),version?.id]);
    if(key!==parts.versionKey){
      const strip=versionButtons(unit);if(parts.strip)parts.strip.replaceWith(strip);else card.append(strip);
      parts.strip=strip;parts.versionKey=key;
    }
    card.classList.toggle("focused",state.unit===unit.id);return card;
  }
  function renderGrid() {
    const container=$("storyboard"),desired=[],visibleCards=new Set(),visibleScenes=new Set();
    const scenes=state.data.scenes.filter(scene=>!state.scene||state.scene===scene.id);
    const matchesByScene=new Map(scenes.map(scene=>[scene.id,filteredUnits(scene)]));
    const page=boardPage([...matchesByScene.values()].flat(),state.page,state.pageTarget);
    state.page=page.page;state.pageTarget=undefined;
    const pageIds=new Set(page.units.map(unit=>unit.id));
    setText($("board-page-status"),`Items ${page.total?page.start+1:0}–${Math.min(page.start+page.units.length,page.total)} of ${page.total} · Page ${page.page+1} of ${page.pages}`);
    $("board-pages").hidden=page.pages<=1||container.hidden;
    $("board-previous").disabled=page.page===0;$("board-next").disabled=page.page===page.pages-1;
    const active=document.activeElement;
    if((active===$("board-previous")||active===$("board-next"))&&(active.disabled||$("board-pages").hidden)||active===$("board-page-status")&&$("board-pages").hidden){
      ($("board-pages").hidden?$("story-tab"):$("board-page-status")).focus({preventScroll:true});
    }
    for(const scene of scenes){
      const all=matchesByScene.get(scene.id),units=all.filter(unit=>pageIds.has(unit.id));if(!units.length)continue;
      let record=sceneGroups.get(scene.id);
      if(!record){
        const group=node("details","scene-group"),heading=node("summary","scene-heading"),title=node("span"),count=node("small"),grid=node("div","grid");
        group.dataset.scene=scene.id;heading.append(title,count);group.append(heading,grid);
        record={group,title,count,grid};sceneGroups.set(scene.id,record);
        group.addEventListener("toggle",()=>{
          if(!group.isConnected||group.open===record.wasOpen)return;
          for(const set of [state.collapsed,state.searchCollapsed]){if(group.open)set.delete(scene.id);else set.add(scene.id);}
          renderGrid();
        });
      }
      const open=!(state.query.length?state.searchCollapsed:state.collapsed).has(scene.id);
      record.wasOpen=open;record.group.open=open;
      setText(record.title,scene.title);setText(record.count,`${units.length===all.length?units.length:`${units.length} of ${all.length}`} ${unitName()}${all.length===1?"":"s"}`);
      const children=open?units.map(unit=>{visibleCards.add(unit.id);return unitCard(unit);}):[];
      reconcile(record.grid,children);desired.push(record.group);visibleScenes.add(scene.id);
    }
    for(const id of sceneGroups.keys())if(!visibleScenes.has(id))sceneGroups.delete(id);
    for(const id of cards.keys())if(!visibleCards.has(id))cards.delete(id);
    if(!desired.length)desired.push(node("p","browse-empty","No matching items in this scene and language. Clear the search or choose All scenes."));
    reconcile(container,desired);highlight();
  }
  const referenceContext=()=>({data:state.data,pin:state.board,language:state.language});
  const referenceValue=(unit,version,span,review,target,context=referenceContext())=>buildVersionReference(unit,version,span,review,target,context);
  const matchReference=raw=>resolveReference(raw,referenceContext());
  function copyReference(reference, label, success, accessibleLabel = "Review reference") {
    const text = JSON.stringify(reference, null, 2);
    const control = node("div", "review-reference");
    const button = node("button", "marker", label);
    const status = node("p", "muted");
    status.setAttribute("role", "status");
    button.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(text);
        status.textContent = success;
      } catch {
        const fallback = node("textarea");
        fallback.setAttribute("aria-label", accessibleLabel);
        fallback.readOnly = true;
        fallback.value = text;
        control.append(fallback);
        fallback.select();
        button.disabled = true;
        status.textContent = "Clipboard unavailable. Copy the selected reference.";
      }
    });
    control.append(button, status);
    return control;
  }
  function reviewReference(unit, version, span, review, target, context) {
    return copyReference(referenceValue(unit,version,span,review,target,context),target?`Copy reference for ${target}`:"Copy review reference","Review reference copied.");
  }
  function renderComparisonReference() {
    const snapshot=comparison;
    const version=side=>snapshot.versions.find(v=>v.id===$("compare-"+side).value);
    const reference=comparisonReferenceValue(snapshot.unit,version("left"),version("right"),snapshot);
    $("comparison-reference").replaceChildren(copyReference(reference,"Copy comparison reference","Comparison reference copied.","Comparison reference"));
  }
  function renderComparisonSide(side) {
    const snapshot=comparison,version=snapshot.versions.find(v=>v.id===$("compare-"+side).value);
    const root=$("compare-"+side+"-detail");root.replaceChildren();
    root.append(node("span",`pill ${version.designation}`,designation(version)),image(version,"preview-button comparison-image"));
    const list=node("dl");
    for(const [label,value] of [["Asset",version.asset.logical_id],["SHA-256",version.asset.sha256],["Bytes",version.asset.bytes.toLocaleString()],["Media type",version.asset.media_type],["Language",version.language||"Shared across languages"]])list.append(node("dt","",label),node("dd","",value));
    const span=snapshot.unit.spans.find(s=>s.language===snapshot.language);
    const review=snapshot.unit.review_spans?.find(s=>s.language===snapshot.language);
    root.append(list,reviewReference(snapshot.unit,version,span,review,undefined,snapshot));
  }
  function updateComparisonStatus() {
    if(!comparison)return;
    const status=state.data.basis_sha256===comparison.basis?
      "Comparison snapshot. Viewing does not select or approve either version.":
      "New observations are available. This comparison preserves its original references. Close and reopen to include updates.";
    $("comparison-status").textContent=status+($("compare-left").value===$("compare-right").value?" Both sides show the same version.":"")+(comparison.importedBasis&&comparison.importedBasis!==comparison.basis?" Opened from an earlier reference; its original observation basis is unverified. These exact versions match the current observations.":"");
  }
  function openComparison(unit, opener, requested) {
    const snapshot=structuredClone({unit,data:{project:state.data.project,work_id:state.data.work_id,source_commit:state.data.source_commit},language:requested?.language||state.language,basis:state.data.basis_sha256,pin:state.board});
    snapshot.versions=snapshot.unit.versions.filter(v=>!v.language||v.language===snapshot.language);
    if(snapshot.versions.length<(requested?1:2))return;
    const left=requested?snapshot.versions.find(v=>v.id===requested.left):snapshot.versions.findLast(v=>v.designation==="selected")||snapshot.versions[0];
    const right=requested?snapshot.versions.find(v=>v.id===requested.right):snapshot.versions.find(v=>v.id===chosen(unit)?.id&&v.id!==left.id)
      ||snapshot.versions.findLast(v=>v.designation==="candidate"&&v.id!==left.id)
      ||snapshot.versions.find(v=>v.id!==left.id);
    comparison={...snapshot,opener,importedBasis:requested?.basis};
    $("comparison-title").textContent=`${unit.display_id} · Compare versions`;
    $("comparison-context").textContent=`${unit.title} · ${snapshot.language.toUpperCase()} · Source ${snapshot.data.source_commit.slice(0,10)}`;
    for(const [side,version] of [["left",left],["right",right]]){
      const select=$("compare-"+side);select.replaceChildren();
      for(const optionVersion of snapshot.versions){const option=node("option","",`${optionVersion.label} · ${designation(optionVersion)}`);option.value=optionVersion.id;select.append(option);}
      select.value=version.id;renderComparisonSide(side);
    }
    renderComparisonReference();updateComparisonStatus();$("comparison").showModal();
  }
  function showReference(match) {
    if(match.cue){
      review=null;audio.pause();
      cueSheet.pauseAll();
      if(state.language!==match.cue.language)state.cue=null;
      state.language=match.cue.language;state.scene=null;$("search").value="";state.query=[];
      showTab(true);render();cueSheet.reveal(match.cue.id);setCue(match.cue.id);
      // Auditions keep their own media clock. Opening never seeks or plays either recording.
      const key=recordingKey(match.cue,match.candidate);
      const control=[...$("cue-sheet").querySelectorAll("[data-recording]")].find(item=>item.dataset.recording===key);
      const target=control?.querySelector("button");target?.focus();target?.scrollIntoView({block:"center"});return;
    }
    if(match.right){openComparison(match.unit,$("open-reference"),{left:match.left.id,right:match.right.id,language:match.language,basis:match.basis});return;}
    review=null;
    if(state.language!==match.language){audio.pause();state.cue=null;}
    state.language=match.language;state.scene=match.unit.scene_id;state.unit=match.unit.id;state.pageTarget=match.unit.id;
    state.versions.set(match.unit.id,match.left.id);state.collapsed.delete(match.unit.scene_id);
    $("search").value="";state.query=[];showTab(false);render();selectUnit(match.unit);
    const target=$("inspector").querySelector('select[aria-label="Panel or lettering ID"]');
    if(match.target&&target){target.value=match.target;target.dispatchEvent(new Event("change"));target.focus();target.scrollIntoView({block:"center"});}
    else{const title=cards.get(match.unit.id)?.querySelector(".card-title");title?.focus();title?.scrollIntoView({block:"center"});}
  }
  function renderInspector() {
    const name=unitName();
    const unit=state.index.unitById.get(state.unit),container=$("inspector"),selected=unit&&chosen(unit);
    const linked=unit?.spans.find(span=>span.language===state.language),linkedCue=state.index.cueById.get(linked?.cue_id);
    const relatedApprovals=(state.data.approvals||[]).filter(approval=>approval.subject.logical_id===selected?.asset.logical_id);
    const identity=JSON.stringify([unit?.id,state.language]);
    const signature=JSON.stringify([[state.data.project,state.data.work_id,state.data.source_commit,state.board,state.language],state.data.format,unit&&{id:unit.id,scene_id:unit.scene_id,story_id:unit.story_id,display_id:unit.display_id,semantic_id:unit.semantic_id,title:unit.title,versions:versions(unit),span:linked,review:unit.review_spans?.find(span=>span.language===state.language),targets:unit.review_targets},selected?.id,linkedCue&&[linkedCue.id,linkedCue.text,linkedCue.sample_rate],relatedApprovals]);
    if(signature===inspectorSignature)return;
    const sameItem=identity===inspectorIdentity,sourceOpen=sameItem&&container.querySelector("details")?.open;
    const targetValue=sameItem&&container.querySelector('select[aria-label="Panel or lettering ID"]')?.value;
    inspectorIdentity=identity;inspectorSignature=signature;
    const root=node("div");
    if(!unit){root.append(node("p","muted",`Choose a ${name} to inspect its versions and cue.`));reconcile(container,[...root.children]);inspectorPreviewKey=null;return;}
    const previewKey=JSON.stringify([state.data.format,selected?.asset,selected?.preview]);
    const retainedPreview=previewKey===inspectorPreviewKey?container.querySelector(".detail-image"):null;
    inspectorPreviewKey=previewKey;
    let previewPlaceholder;
    const version=chosen(unit);root.append(node("h2","",unit.display_id),node("p","muted",unit.title));
    if(state.data.format!=="spoken"){
      previewPlaceholder=retainedPreview?node("span"):image(version,"preview-button detail-image");root.append(previewPlaceholder);
      const img=retainedPreview?.querySelector("img");if(img)img.alt=`${version.label} preview`;
    }
    if(version)root.append(node("span",`pill ${version.designation}`,designation(version)));
    root.append(versionButtons(unit));
    if(state.data.format!=="spoken"&&versions(unit).length>1){
      const compare=node("button","browse-button compare-button","Compare versions");compare.id="compare-versions";
      compare.addEventListener("click",()=>{const current=state.index.unitById.get(unit.id);if(current)openComparison(current,compare);});root.append(compare);
    }
    const span=unit.spans.find(s=>s.language===state.language),cue=state.index.cueById.get(span?.cue_id);
    if(cue){root.append(node("h3","","CUE · "+cue.id),node("p","transcript",cue.text),node("p","muted",`${name[0].toUpperCase()+name.slice(1)} starts at ${clock(span.start_sample/cue.sample_rate)} on this cue’s clock.`));}
    const review=unit.review_spans?.find(s=>s.language===state.language);
    if(review){
      const start=clock(review.start_sample/review.sample_rate);
      const end=clock(review.end_sample/review.sample_rate);
      root.append(node("h3","","Scene review timing"),node("p","",`${start}–${end}`));
    }
    if(version){
      root.append(reviewReference(unit, version, span, review));
      if(unit.review_targets?.length){
        const select=node("select");
        select.setAttribute("aria-label","Panel or lettering ID");
        for(const target of unit.review_targets){
          const option=node("option","",target);
          option.value=target;
          select.append(option);
        }
        if(targetValue&&unit.review_targets.includes(targetValue))select.value=targetValue;
        const panelReference=node("div");
        const renderTarget=()=>panelReference.replaceChildren(reviewReference(unit,version,span,review,select.value));
        select.addEventListener("change",renderTarget);
        renderTarget();
        root.append(select,panelReference);
      }
    }
    const details=node("details");details.open=!!sourceOpen;details.append(node("summary","","Source & lineage"));const list=node("dl");
    const approvals=(state.data.approvals||[]).filter(a=>a.subject.logical_id===version?.asset.logical_id);
    const recorded=version?.approval_reference || approvals.some(a=>exactSubject(a.subject,version?.asset));
    for(const [label,value] of [["Story",unit.story_id],["Semantic event",unit.semantic_id],["Asset",version?.asset.logical_id],["SHA-256",version?.asset.sha256],["Approval",recorded?"Reference recorded; authority not verified by this viewer.":"No approval reference on this version."]]){if(value){list.append(node("dt","",label),node("dd","",value));}}details.append(list);root.append(details);
    for(const approval of approvals){const exact=exactSubject(approval.subject,version?.asset);list.append(node("dt","",exact?"Approval reference · exact subject, authority unverified":"Approval reference · different subject, does not approve this version"),node("dd","",`${approval.subject.logical_id} · ${approval.subject.sha256}`),node("dt","","Evidence"),node("dd","",`${approval.evidence.logical_id} · ${approval.evidence.sha256}`));}
    reconcile(container,[...root.children].map(child=>child===previewPlaceholder&&retainedPreview?retainedPreview:child));
  }
  function seekCue(sample) {
    const cue = activeCue();
    if (!cue?.preview) return;
    pendingSeek = sample / cue.sample_rate;
    applyPendingSeek();
  }
  function applyPendingSeek() {
    if (pendingSeek === null || audio.readyState < 1) return;
    audio.currentTime = pendingSeek;
    pendingSeek = null;
  }
  function setCue(id) {
    const cue=state.index.cueById.get(id);
    if(!cue){selectedPlayback=null;pendingSeek=null;audio.pause();audio.removeAttribute("src");state.cue=null;$("cue-title").textContent="No cue in this language";$("cue-clock").textContent="";$("markers").replaceChildren();return;}
    const key=JSON.stringify([recordingKey(cue),cue.sample_rate,cue.samples,cue.preview]);
    const same=selectedPlayback===key,changed=selectedPlayback!==null&&!same&&state.cue===id;selectedPlayback=key;state.cue=id;
    if(!same){pendingSeek=null;audio.pause();if(cue.preview)audio.src=cue.preview;else audio.removeAttribute("src");audio.load();}
    $("cue-title").textContent=cue.title;$("cue-clock").textContent=`${cue.language.toUpperCase()} · ${cue.sample_rate.toLocaleString()} Hz · ${cue.samples.toLocaleString()} samples`;
    $("audio-status").textContent=state.data.format==="spoken"?"Edition audio · press Play to listen.":cue.preview?"Selected recording · press Play to listen. Source text and clocks remain unchanged.":"No preview declared for this selected recording.";
    if(changed&&cue.preview)$("audio-status").textContent="Selected recording or clock changed. Playback paused; no replacement was played.";
    const markers=$("markers");markers.replaceChildren();for(const marker of cue.markers){const button=node("button","marker",marker.word);button.dataset.sample=marker.sample;button.title=marker.semantic_id;button.append(node("time","",clock(marker.sample/cue.sample_rate)));button.addEventListener("click",()=>seekCue(marker.sample));markers.append(button);}highlight();
  }
  function highlight(){const cue=activeCue();if(!cue)return;const sample=Math.floor((audio.currentTime||0)*cue.sample_rate);$("playhead").textContent=clock(audio.currentTime||0);
    for(const card of $("storyboard").querySelectorAll(".unit-card")){const unit=state.index.unitById.get(card.dataset.unit);card.classList.toggle("is-playing",!audio.paused&&unit.spans.some(s=>s.language===state.language&&s.cue_id===cue.id&&sample>=s.start_sample&&sample<s.end_sample));}
    const active=cue.markers.filter(m=>m.sample<=sample).at(-1);for(const button of $("markers").children)button.classList.toggle("active",Number(button.dataset.sample)===active?.sample);
  }
  const cueSheet=createCueSheet({root:$("cue-sheet"),pages:$("cue-pages"),tab:$("cue-tab"),playback:$("audition-playback"),selectedAudio:audio,copyReference,clock,
    onSelect:id=>{setCue(id);audio.scrollIntoView({block:"center",behavior:"smooth"});},
    onReveal:id=>{$("search").value="";state.query=[];state.scene=null;render();showTab(true);if(id)cueSheet.reveal(id);$("cue-tab").focus({preventScroll:true});},
  });
  let cuesMounted=false;
  function renderCues(){
    // Defer never-opened cue DOM. Once mounted, reconcile even while hidden so
    // exact audition retirement and persistent playback remain independent of tabs.
    if(!cuesMounted&&$("cue-sheet").hidden)return;
    cuesMounted=true;cueSheet.render({data:state.data,pin:state.board,index:state.index,visible:filteredCues(),scope:JSON.stringify([state.language,state.scene,state.query])});
  }
  function renderTasks(){
    const root=$("tasks"),desired=[],keys=new Set();
    for(const [id,task] of Object.entries(state.data.tasks)){
      let record=taskRows.get(id);
      if(!record){
        const row=node("div","task"),icon=node("span","task-icon"),text=node("div"),title=node("strong","",id),detail=node("small"),status=node("span");
        row.dataset.task=id;text.append(title,detail);row.append(icon,text,status);record={row,icon,detail,status};taskRows.set(id,record);
      }
      setText(record.icon,task.state==="retained-recorded"?"◇":"◷");
      setText(record.detail,task.attempt_id||task.code||(state.data.observation_mode==="snapshot"?"Journal not observed in snapshot mode":"Waiting for a journal observation"));
      record.status.className=`pill ${task.state==="waiting"?"waiting":""}`;setText(record.status,task.label);
      desired.push(record.row);keys.add(id);
    }
    for(const id of taskRows.keys())if(!keys.has(id))taskRows.delete(id);
    if(!desired.length)desired.push(node("p","muted","No workflow journals are attached to this view."));
    reconcile(root,desired);
  }
  function showTab(cues) {
    $("storyboard").hidden=cues;$("cue-sheet").hidden=!cues;
    $("story-tab").setAttribute("aria-selected",String(!cues));
    $("cue-tab").setAttribute("aria-selected",String(cues));
    $("story-tab").tabIndex=cues?-1:0;$("cue-tab").tabIndex=cues?0:-1;
    $("scene-controls").hidden=cues;
    $("board-pages").hidden=cues||!state.data||$("board-next").disabled&&$("board-previous").disabled;
    if(cues&&!cuesMounted&&state.data){indexView();renderCues();}
    cueSheet.updateVisibility();
  }
  function renderReviewNavigation() {
    $("review-navigation").hidden=!review;
    if(!review)return;
    const position=attentionItems.findIndex(item=>item.key===review.key);
    const current=attentionItems[position];
    $("review-position").textContent=current?`${state.language.toUpperCase()} · ${position+1} of ${attentionItems.length} · ${current.title}`:`${state.language.toUpperCase()} · Outside current queue · ${review.title}`;
    $("review-reason").textContent=current?current.reason:"This item is no longer in this filter or observation. Start the queue again or choose another item. No review decision was recorded.";
    $("review-previous").disabled=position<=0;
    $("review-next").disabled=position<0||position===attentionItems.length-1;
    const unit=current?.unitId&&state.index.unitById.get(current.unitId);
    $("review-compare").hidden=!(unit&&state.data.format!=="spoken"&&versions(unit).length>1);
    const active=document.activeElement;
    if((active===$("review-previous")||active===$("review-next"))&&active.disabled||active===$("review-compare")&&active.hidden)$("review-position").focus({preventScroll:true});
  }
  function openReviewItem(item, control) {
    if(!item)return;
    review={key:item.key,title:item.title};item.action();renderReviewNavigation();
    if(control)(control.disabled?$("review-position"):control).focus({preventScroll:true});
  }
  function preserveBoardFocus() {
    const active=document.activeElement;
    if(!active||active.closest("#comparison"))return ()=>{};
    const card=active.closest(".unit-card"),group=active.closest(".scene-group");
    const task=active.closest("#tasks [data-task]");
    const nav=active.closest("#scenes button"),inspector=$("inspector").contains(active);
    const unitId=card?.dataset.unit||(inspector?state.unit:null),versionId=active.dataset.version;
    const versionIn=root=>[...(root?.querySelectorAll(".version-chip")||[])].find(button=>button.dataset.version===versionId);
    let locate;
    const recording=active.closest("[data-recording]"),cueRow=active.closest(".cue-row"),audition=active.closest("[data-audition]");
    if(recording){const key=recording.dataset.recording,tag=active.tagName;locate=()=>[...$("cue-sheet").querySelectorAll("[data-recording]")].find(item=>item.dataset.recording===key)?.querySelector(tag);}
    else if(audition){const key=audition.dataset.audition;locate=()=>[...$("cue-sheet").querySelectorAll("[data-audition]")].find(item=>item.dataset.audition===key)?.querySelector("audio");}
    else if(cueRow){const id=cueRow.dataset.cue;locate=()=>[...$("cue-sheet").querySelectorAll(".cue-row")].find(item=>item.dataset.cue===id);}
    else if(task){const id=task.dataset.task;locate=()=>taskRows.get(id)?.row;}
    else if(nav){const id=nav.dataset.scene;locate=()=>[...$("scenes").children].find(button=>button.dataset.scene===id);}
    else if(group&&active.tagName==="SUMMARY"){
      const id=group.dataset.scene;locate=()=>[...$("storyboard").children].find(item=>item.dataset.scene===id)?.querySelector("summary");
    }else if(card){
      const selector=active.classList.contains("card-title")?".card-title":active.getAttribute("role")==="button"?".preview-button":null;
      if(versionId)locate=()=>versionIn(cards.get(unitId));
      else if(selector)locate=()=>cards.get(unitId)?.querySelector(selector);
    }else if(inspector){
      if(versionId)locate=()=>versionIn($("inspector"));
      else if(active.id==="compare-versions")locate=()=>$("compare-versions");
      else if(active.tagName==="SUMMARY")locate=()=>$("inspector").querySelector("summary");
    }
    if(!locate)return ()=>{};
    return ()=>{
      if(active.isConnected&&!active.disabled&&!active.closest("[hidden]"))return;
      const activityHeading=$("tasks").previousElementSibling.querySelector("h2");activityHeading.tabIndex=-1;
      const fallback=task?activityHeading:(recording||cueRow||audition)?($("audition-playback").hidden?$("cue-tab"):$("audition-context")):cards.get(unitId)?.querySelector(".card-title")||$("story-tab");
      const target=locate();(target&&!target.disabled&&!target.closest("[hidden]")?target:fallback).focus({preventScroll:true});
    };
  }
  function renderOverview() {
    const data=state.data, root=$("attention-items");
    const focusKey=root.contains(document.activeElement)?document.activeElement.dataset.attention:null;
    const cues=state.index.cues;
    const visibleUnits=state.index.units;
    const allVersions=visibleUnits.flatMap(versions);
    const declared=allVersions.filter(v=>v.preview).length+cues.filter(c=>c.preview).length;
    $("overview-scope").textContent=`${state.language.toUpperCase()} · All scenes`;
    $("overview-description").textContent=`${data.scenes.length} scene${data.scenes.length===1?"":"s"} · ${declared} preview declaration${declared===1?"":"s"} · ${data.observation_mode==="snapshot"?"Snapshot; journals are not observed":"Live journal observations"}. Media loads when viewed.`;
    const allItems=[];
    const add=(key,title,reason,kinds,action,unitId=null)=>allItems.push({key,title,reason,kinds,action,unitId});
    const openUnit=(unit,version)=>{
      $("search").value="";state.query=[];state.collapsed.delete(unit.scene_id);
      state.scene=unit.scene_id;if(version)state.versions.set(unit.id,version.id);
      state.unit=unit.id;state.pageTarget=unit.id;showTab(false);render();selectUnit(unit);
      const title=[...$("storyboard").querySelectorAll(".unit-card")].find(card=>card.dataset.unit===unit.id)?.querySelector(".card-title");
      title?.focus();title?.scrollIntoView({block:"center"});
    };
    for(const unit of visibleUnits){
      const list=versions(unit);
      if(!list.length)add(`unit:${unit.id}`,unit.display_id,"No version in this language",["missing"],()=>openUnit(unit),unit.id);
      for(const version of list){
        const reasons=[],kinds=[];
        if(version.designation==="candidate"){reasons.push("Unselected candidate");kinds.push("candidates");}
        if(!version.preview){reasons.push("No preview declared");kinds.push("missing");}
        if(reasons.length)add(`version:${unit.id}:${version.id}`,`${unit.display_id} · ${version.label}`,reasons.join(" · "),kinds,()=>openUnit(unit,version),unit.id);
      }
    }
    for(const cue of cues){
      const candidates=(state.index.candidates.get(cue.id)||[]).length;
      const reasons=[],kinds=[];if(!cue.preview){reasons.push("No selected recording preview declared");kinds.push("missing");}
      if(candidates){reasons.push(`${candidates} unselected recording${candidates===1?"":"s"}`);kinds.push("candidates");}
      if(reasons.length)add(`cue:${cue.id}`,cue.title,reasons.join(" · "),kinds,()=>{$("search").value="";state.query=[];state.scene=null;render();showTab(true);cueSheet.reveal(cue.id);setCue(cue.id);audio.focus();audio.scrollIntoView({block:"center"});});
    }
    for(const [id,task] of Object.entries(data.tasks)){
      if(["updating","needs-recovery","unavailable"].includes(task.state))add(`task:${id}`,id,task.label,["observations"],()=>{
        const row=[...$("tasks").children].find(r=>r.querySelector("strong")?.textContent===id);
        if(row){row.tabIndex=-1;row.focus();row.scrollIntoView({block:"center"});}
      });
    }
    const filter=$("review-filter").value;
    attentionItems=allItems.filter(item=>filter==="all"||item.kinds.includes(filter));
    const buttons=[],keys=new Set();
    for(const item of attentionItems){
      let button=attentionButtons.get(item.key);
      if(!button){
        button=node("button","attention-item");button.dataset.attention=item.key;button.append(node("strong"),node("span"));
        const key=item.key;button.addEventListener("click",()=>openReviewItem(attentionItems.find(current=>current.key===key)));attentionButtons.set(key,button);
      }
      setText(button.firstElementChild,item.title);setText(button.lastElementChild,item.reason);buttons.push(button);keys.add(item.key);
    }
    for(const key of attentionButtons.keys())if(!keys.has(key))attentionButtons.delete(key);
    const count=attentionItems.length;
    $("start-review").disabled=!count;$("start-review").textContent=`Review queue (${count})`;
    $("attention-summary").textContent=count?`${count} item${count===1?"":"s"} to review${filter==="all"?"":` · ${allItems.length} total`}`:"No items in this review filter";
    if(!count)buttons.push(node("p","muted","Choose another review filter to see other items. Media availability and approval authority have not been verified by this overview."));
    reconcile(root,buttons);
    if(focusKey)([...root.children].find(b=>b.dataset.attention===focusKey)||$("attention-summary")).focus({preventScroll:true});
    renderReviewNavigation();
  }
  function renderHeader() {
    const data=state.data,title=`${data.title} · REEL`;
    if(document.title!==title)document.title=title;
    if(!workspaceParts){workspaceParts={project:document.createTextNode(""),work:node("small")};$("workspace").replaceChildren(workspaceParts.project,workspaceParts.work);}
    for(const [element,value] of [[$("title"),data.title],[$("work-id"),data.work_id],[workspaceParts.project,data.project],[workspaceParts.work,data.work_id],[$("source"),`Source ${data.source_commit.slice(0,10)}`],
      [$("unit-label"),unitName().toUpperCase()+"S"],[$("story-tab"),data.format==="spoken"?"Chapters":data.format==="comic"?"Pages":"Storyboard"],[$("unit-count"),data.units.length],[$("cue-count"),state.index.cues.length],
      [$("candidate-count"),data.units.flatMap(versions).filter(v=>v.designation==="candidate").length],[$("waiting-count"),Object.values(data.tasks).filter(t=>["waiting","publishing","updating"].includes(t.state)).length],
      [$("workflow-note"),data.observation_mode==="snapshot"?"Live journal observations unavailable in this snapshot":"Tasks awaiting a completed observation"]])setText(element,value);
    $("synthetic").hidden=!data.synthetic;
    const options=[],languageIds=new Set();
    for(const language of data.languages){
      let option=languageOptions.get(language.id);if(!option){option=node("option");option.value=language.id;languageOptions.set(language.id,option);}
      setText(option,language.label);options.push(option);languageIds.add(language.id);
    }
    for(const id of languageOptions.keys())if(!languageIds.has(id))languageOptions.delete(id);
    reconcile($("language"),options);if($("language").value!==state.language)$("language").value=state.language;
    const buttons=[],sceneIds=new Set();
    for(const scene of [{id:null,title:"All scenes"},...data.scenes]){
      let button=sceneButtons.get(scene.id);
      if(!button){
        const id=scene.id;button=node("button");button.dataset.scene=id||"";
        button.addEventListener("click",()=>{state.scene=id;state.page=0;render();});sceneButtons.set(id,button);
      }
      setText(button,scene.title);button.classList.toggle("active",state.scene===scene.id);
      if(state.scene===scene.id)button.setAttribute("aria-current","true");else button.removeAttribute("aria-current");
      buttons.push(button);sceneIds.add(scene.id);
    }
    for(const id of sceneButtons.keys())if(!sceneIds.has(id))sceneButtons.delete(id);
    reconcile($("scenes"),buttons);
  }
  function render(){const restoreFocus=preserveBoardFocus();indexView();renderHeader();
    renderGrid();renderInspector();renderCues();renderTasks();renderOverview();renderBrowseStatus();setCue(state.cue||state.data.cues.find(c=>c.language===state.language)?.id);updateComparisonStatus();$("open-reference").disabled=false;restoreFocus();
  }
  let observationTag=null;
  async function observe(force){
    const controller=new AbortController(),timeout=setTimeout(()=>controller.abort(),15000);
    try{
      const requestedTag=state.data&&observationTag;
      const response=await fetch("state.json",{cache:"no-store",signal:controller.signal,...(requestedTag?{headers:{"If-None-Match":requestedTag}}:{})});
      const tag=response.headers.get("ETag");let data;
      if(response.status===304){
        if(!requestedTag||tag!==requestedTag){observationTag=null;throw new Error("Unmatched observation validator");}
        data=state.data;
      }else{
        if(!response.ok)throw new Error("Workspace observation unavailable");
        data=await response.json();
      }
      const change=observationChange(state.data,data);if(change==="stale")return;
      observationTag=/^"[a-f0-9]{64}"$/.test(tag||"")?tag:null;
      state.board=data.board_pin;state.data=data;state.language ||=data.languages[0].id;state.unit ||=data.units[0]?.id;
      const uncertain=Object.values(data.tasks).some(t=>["updating","needs-recovery","unavailable"].includes(t.state));$("connection").classList.toggle("warn",uncertain);
      setText($("connection"),data.observation_mode==="snapshot"?"Snapshot view. Reopen to load changes. Live journal observations unavailable.":uncertain?"Connected · Some observations need attention. Existing references remain visible.":"● Connected · Read-only observations update automatically");
      if(change==="changed"||force)render();
      if(force)for(const img of document.querySelectorAll("#storyboard img[hidden], #inspector img[hidden]")){img.hidden=false;img.src=img.getAttribute("src");}
    }catch(error){$("connection").classList.add("warn");setText($("connection"),"Disconnected · Last view preserved. Reopen the host if its session expired. Jobs continue independently.");}
    finally{clearTimeout(timeout);}
  }
  const requestRefresh=createRefreshQueue(observe);
  let refreshPromise=null;
  function refresh(force=false){
    const pending=requestRefresh(force);refreshPromise=pending;
    $("refresh").setAttribute("aria-busy","true");
    return pending.finally(()=>{if(refreshPromise===pending){refreshPromise=null;$("refresh").setAttribute("aria-busy","false");}});
  }
  $("language").addEventListener("change",e=>{audio.pause();review=null;state.page=0;state.language=e.target.value;state.cue=null;render();});$("refresh").addEventListener("click",()=>refresh(true));
  $("review-filter").addEventListener("change",()=>{if(state.data)renderOverview();});
  $("start-review").addEventListener("click",()=>openReviewItem(attentionItems[0]));
  for(const [id,delta] of [["review-previous",-1],["review-next",1]])$(id).addEventListener("click",()=>{
    if(!review)return;const position=attentionItems.findIndex(item=>item.key===review.key);
    if(position>=0)openReviewItem(attentionItems[position+delta],$(id));
  });
  $("review-compare").addEventListener("click",()=>{
    const item=attentionItems.find(item=>item.key===review?.key),unit=item?.unitId&&state.index.unitById.get(item.unitId);
    if(unit){item.action();openComparison(state.index.unitById.get(unit.id),$("review-compare"));}
  });
  $("exit-review").addEventListener("click",()=>{review=null;renderReviewNavigation();($("start-review").disabled?$("review-filter"):$("start-review")).focus({preventScroll:true});});
  $("search").addEventListener("input",()=>{if(state.data)applySearch();});
  $("search").addEventListener("keydown",event=>{if(event.key==="Escape"){event.preventDefault();$("search").value="";if(state.data)applySearch();}});
  $("clear-search").addEventListener("click",()=>{$("search").value="";if(state.data)applySearch();$("search").focus();});
  for(const [id,delta] of [["board-previous",-1],["board-next",1]])$(id).addEventListener("click",()=>{
    state.page+=delta;renderGrid();
    if($(id).disabled)$("board-page-status").focus({preventScroll:true});
    $("storyboard").scrollIntoView({block:"start"});
  });
  $("card-size").addEventListener("change",event=>{$("storyboard").dataset.size=event.target.value;});
  for(const [id,collapsed] of [["expand-scenes",false],["collapse-scenes",true]])$(id).addEventListener("click",()=>{
    if(!state.data)return;
    for(const scene of state.data.scenes)if(!state.scene||state.scene===scene.id){for(const set of [state.collapsed,state.searchCollapsed]){if(collapsed)set.add(scene.id);else set.delete(scene.id);}}
    // Explicit collapse/expand also works during a search.
    renderGrid();
  });
  $("story-tab").addEventListener("click",()=>showTab(false));
  $("cue-tab").addEventListener("click",()=>showTab(true));
  for(const id of ["story-tab","cue-tab"])$(id).addEventListener("keydown",event=>{
    if(["ArrowLeft","ArrowRight","Home","End"].includes(event.key)){
      event.preventDefault();const cues=event.key==="End"||(event.key!=="Home"&&id==="story-tab");
      showTab(cues);$(cues?"cue-tab":"story-tab").focus();
    }
  });
  showTab(false);
  $("open-reference").addEventListener("click",()=>{
    pendingReference=null;$("reference-input").value="";$("reference-error").textContent="";$("reference-dialog").showModal();
  });
  $("cancel-reference").addEventListener("click",()=>$("reference-dialog").close());
  $("reference-input").addEventListener("input",()=>$("reference-error").textContent="");
  $("reference-form").addEventListener("submit",event=>{
    event.preventDefault();const raw=$("reference-input").value;
    try{matchReference(raw);pendingReference=raw;$("reference-dialog").close();}
    catch(error){$("reference-error").textContent=error.message;}
  });
  $("reference-dialog").addEventListener("close",()=>{
    const raw=pendingReference;pendingReference=null;
    if(raw!==null){
      // Recheck after the dialog closes in case an observation arrived meanwhile.
      try{showReference(matchReference(raw));}
      catch(error){$("reference-error").textContent=error.message;$("reference-dialog").showModal();}
    }else $("open-reference").focus();
  });
  $("close-comparison").addEventListener("click",()=>$("comparison").close());
  for(const side of ["left","right"])$("compare-"+side).addEventListener("change",()=>{if(comparison){renderComparisonSide(side);renderComparisonReference();updateComparisonStatus();}});
  $("comparison").addEventListener("close",()=>{
    const previous=comparison;comparison=null;
    $("compare-left-detail").replaceChildren();$("compare-right-detail").replaceChildren();$("comparison-reference").replaceChildren();
    const fallback=previous?.unit.id===state.unit?$("compare-versions"):$("story-tab");
    const opener=previous?.opener;
    (opener?.isConnected&&!opener.closest("[hidden]")&&!opener.disabled?opener:fallback)?.focus({preventScroll:true});
  });
  for(const event of ["timeupdate","play","pause","ended"])audio.addEventListener(event,highlight);
  audio.addEventListener("play", () => {
    if(!audio.paused)cueSheet.pauseAll();
  });
  audio.addEventListener("loadedmetadata",()=>{applyPendingSeek();const cue=activeCue();if(cue&&Math.abs(audio.duration-cue.samples/cue.sample_rate)>.1)$("audio-status").textContent="Preview duration differs from the declared take clock. No timing was changed.";});audio.addEventListener("error",()=>{pendingSeek=null;$("audio-status").textContent="Recording preview unavailable. The selected take and its clock are preserved.";});
  refresh();state.poll=setInterval(()=>refresh(),2000);
})();
