"use strict";
(() => {
  const $ = id => document.getElementById(id);
  const state = {data:null, language:null, scene:null, unit:null, versions:new Map(), cue:null, epoch:0, revision:0, board:null, poll:null, query:[], collapsed:new Set(), searchCollapsed:new Set(), index:null};
  const audio = $("audio");
  const cards = new Map();
  let comparison = null;
  let attentionItems = [];
  let review = null;
  let pendingReference = null;
  let pendingSeek = null;
  const node = (tag, cls, text) => {const n=document.createElement(tag);if(cls)n.className=cls;if(text!==undefined)n.textContent=text;return n;};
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
  const searchable = values => values.filter(v=>v!=null).join(" ").normalize("NFKD").replace(/\p{M}/gu,"").toLowerCase();
  const matches = text => state.query.every(term=>text.includes(term));
  function indexView() {
    if(state.index?.basis===state.data.basis_sha256&&state.index?.language===state.language)return;
    const data=state.data;
    const cues=data.cues.filter(c=>c.language===state.language);
    const units=data.units.filter(u=>!u.spans.length||u.spans.some(s=>s.language===state.language));
    const index={basis:data.basis_sha256,language:state.language,units,cues,unitById:new Map(data.units.map(u=>[u.id,u])),cueById:new Map(cues.map(c=>[c.id,c])),sceneUnits:new Map(),sceneCues:new Map(),unitSearch:new Map(),cueSearch:new Map(),candidates:new Map()};
    const scenes=new Map(data.scenes.map(s=>[s.id,s]));
    const cueFields=c=>[c.id,c.semantic_id,c.title,c.text];
    const unitFields=u=>[u.id,u.display_id,u.story_id,u.semantic_id,u.title,scenes.get(u.scene_id)?.title,u.scene_id,...versions(u).flatMap(v=>[v.id,v.label,v.asset.logical_id])];
    const cueUnits=new Map();
    for(const unit of units){
      if(!index.sceneUnits.has(unit.scene_id))index.sceneUnits.set(unit.scene_id,[]);
      index.sceneUnits.get(unit.scene_id).push(unit);
      const linked=unit.spans.filter(s=>s.language===state.language).map(s=>index.cueById.get(s.cue_id)).filter(Boolean);
      index.unitSearch.set(unit.id,searchable([...unitFields(unit),...linked.flatMap(cueFields)]));
      for(const cue of linked){
        if(!index.sceneCues.has(unit.scene_id))index.sceneCues.set(unit.scene_id,new Set());
        index.sceneCues.get(unit.scene_id).add(cue.id);
        if(!cueUnits.has(cue.id))cueUnits.set(cue.id,[]);
        cueUnits.get(cue.id).push(unit);
      }
    }
    for(const candidate of data.cue_candidates){
      if(candidate.cue.language!==state.language)continue;
      if(!index.candidates.has(candidate.cue.id))index.candidates.set(candidate.cue.id,[]);
      index.candidates.get(candidate.cue.id).push(candidate);
    }
    for(const cue of cues)index.cueSearch.set(cue.id,searchable([...cueFields(cue),...(cueUnits.get(cue.id)||[]).flatMap(unitFields),...(index.candidates.get(cue.id)||[]).map(c=>c.label)]));
    state.index=index;
  }
  const filteredUnits = scene => (state.index.sceneUnits.get(scene.id)||[]).filter(u=>matches(state.index.unitSearch.get(u.id)));
  const filteredCues = () => state.index.cues.filter(c=>(!state.scene||state.index.sceneCues.get(state.scene)?.has(c.id))&&matches(state.index.cueSearch.get(c.id)));
  function renderBrowseStatus() {
    const units=state.data.scenes.filter(s=>!state.scene||s.id===state.scene).reduce((count,scene)=>count+filteredUnits(scene).length,0);
    $("browse-results").textContent=`${units} of ${state.index.units.length} ${unitName()}${state.index.units.length===1?"":"s"} · ${filteredCues().length} of ${state.index.cues.length} cues · ${state.scene?state.data.scenes.find(s=>s.id===state.scene)?.title:"All scenes"}`;
    $("clear-search").hidden=!$("search").value;
  }
  function applySearch() {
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
    const strip=node("div","version-strip");
    for(const version of versions(unit)){
      const button=node("button",`version-chip${chosen(unit)?.id===version.id?" active":""}`,version.label);
      button.dataset.version=version.id;button.setAttribute("aria-label",`${unit.display_id}: ${version.label}, ${designation(version)}`);
      button.addEventListener("click",()=>{
        const inspector=$("inspector").contains(button),focused=document.activeElement===button;
        state.versions.set(unit.id,version.id);state.unit=unit.id;
        const previous=cards.get(unit.id);if(previous?.isConnected)previous.replaceWith(unitCard(unit));
        focusCards();renderInspector();highlight();
        if(focused){const root=inspector?$("inspector"):cards.get(unit.id);[...root.querySelectorAll(".version-chip")].find(b=>b.dataset.version===version.id)?.focus({preventScroll:true});}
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
    const version=chosen(unit),card=node("article",`unit-card${state.unit===unit.id?" focused":""}`);card.dataset.unit=unit.id;
    if(state.data.format!=="spoken"){
      const preview=image(version);preview.setAttribute("role","button");preview.tabIndex=0;preview.setAttribute("aria-label",`Inspect ${unit.display_id}: ${unit.title}`);
      preview.addEventListener("click",()=>selectUnit(unit));preview.addEventListener("keydown",e=>{if(e.key==="Enter"||e.key===" "){e.preventDefault();selectUnit(unit);}});
      preview.append(node("span",`preview-badge ${version?.designation||"waiting"}`,version?designation(version):"Planned"));card.append(preview);
    }
    const body=node("div","card-body"),title=node("button","card-title");title.append(node("strong","",unit.display_id),node("span","",unit.title));title.addEventListener("click",()=>selectUnit(unit));body.append(title);
    const meta=node("div","card-meta"),task=state.data.tasks[unit.task];meta.append(node("span","",unit.story_id),node("span","",task?.label||`${versions(unit).length} version${versions(unit).length===1?"":"s"}`));body.append(meta);
    card.append(body,versionButtons(unit));cards.set(unit.id,card);return card;
  }
  function renderGrid() {
    const container=$("storyboard");container.replaceChildren();cards.clear();
    for(const scene of state.data.scenes){if(state.scene && state.scene!==scene.id)continue;
      const units=filteredUnits(scene);
      if(!units.length)continue;
      const group=node("details","scene-group");group.dataset.scene=scene.id;group.open=!(state.query.length?state.searchCollapsed:state.collapsed).has(scene.id);
      const heading=node("summary","scene-heading");heading.append(node("span","",scene.title),node("small","",`${units.length} ${unitName()}${units.length===1?"":"s"}`));group.append(heading);
      const grid=node("div","grid");
      const fill=()=>{for(const unit of units)grid.append(unitCard(unit));};
      if(group.open)fill();group.append(grid);container.append(group);
      let wasOpen=group.open;
      group.addEventListener("toggle",()=>{
        if(!group.isConnected||group.open===wasOpen)return;wasOpen=group.open;
        if(group.open){state.collapsed.delete(scene.id);state.searchCollapsed.delete(scene.id);fill();}else{state.collapsed.add(scene.id);state.searchCollapsed.add(scene.id);for(const unit of units)cards.delete(unit.id);grid.replaceChildren();}
        highlight();
      });
    }
    if(!container.children.length)container.append(node("p","browse-empty","No matching items in this scene and language. Clear the search or choose All scenes."));
    highlight();
  }
  function referenceValue(unit, version, span, review, target, context = {data:state.data,language:state.language}) {
    const language = context.language;
    return {
      project: context.data.project,
      work_id: context.data.work_id,
      source_commit: context.data.source_commit,
      board_pin: context.pin||context.data.board_pin,
      unit_id: unit.id,
      scene_id: unit.scene_id,
      story_id: unit.story_id,
      display_id: unit.display_id,
      semantic_id: unit.semantic_id,
      language,
      version: {id: version.id, designation: version.designation, asset: version.asset},
      ...(target && {review_target: target}),
      ...(span && {cue_span: span}),
      ...(review && {scene_review_span: review}),
    };
  }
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
  function cueReferenceValue(cue, candidate) {
    return {
      schema:"reel.workflow-cue-reference.v1",
      project:state.data.project,work_id:state.data.work_id,source_commit:state.data.source_commit,board_pin:state.board,
      cue:{id:cue.id,semantic_id:cue.semantic_id,language:cue.language},
      selected_context:{take:cue.selected_take,sample_rate:cue.sample_rate,samples:cue.samples},
      recording:candidate?{designation:"candidate",asset:candidate.asset,task:candidate.task}:{designation:"selected",asset:cue.selected_take},
    };
  }
  const recordingKey=(cue,candidate)=>JSON.stringify([cue.language,cue.id,candidate?.task||null,candidate?.asset||cue.selected_take]);
  function cueReference(cue,candidate) {
    const control=copyReference(cueReferenceValue(cue,candidate),candidate?"Copy audition reference":"Copy selected take reference","Recording reference copied.","Recording reference");
    control.dataset.recording=recordingKey(cue,candidate);
    return control;
  }
  function matchCueReference(ref) {
    const cues=state.data.cues.filter(cue=>sameValue(ref.cue,{id:cue.id,semantic_id:cue.semantic_id,language:cue.language}));
    if(cues.length!==1)throw new Error("The referenced cue is missing or ambiguous in this board. No substitute was opened.");
    const cue=cues[0];
    let candidate;
    if(ref.recording?.designation==="candidate"){
      const candidates=state.data.cue_candidates.filter(item=>item.cue.id===cue.id&&item.cue.language===cue.language&&sameValue(ref.recording,{designation:"candidate",asset:item.asset,task:item.task}));
      if(candidates.length!==1)throw new Error("The referenced audition is absent, changed or ambiguous. No substitute was opened.");
      candidate=candidates[0];
    }
    if(!sameValue(ref,cueReferenceValue(cue,candidate)))throw new Error("The recording reference or selected clock context has changed. No timing was changed.");
    return {cue,candidate};
  }
  function renderComparisonReference() {
    const snapshot=comparison;
    const span=snapshot.unit.spans.find(s=>s.language===snapshot.language);
    const review=snapshot.unit.review_spans?.find(s=>s.language===snapshot.language);
    const value=side=>referenceValue(snapshot.unit,snapshot.versions.find(v=>v.id===$("compare-"+side).value),span,review,undefined,snapshot);
    const {version:a,...context}=value("left"),{version:b}=value("right");
    const reference={schema:"reel.workflow-comparison-reference.v1",...context,board_pin:snapshot.pin,basis_sha256:snapshot.basis,versions:{a,b}};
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
  const sameValue=(value,expected)=>{
    if(!expected||typeof expected!=="object")return value===expected;
    return !!value&&typeof value==="object"&&!Array.isArray(value)&&Object.keys(value).length===Object.keys(expected).length&&Object.keys(expected).every(key=>Object.hasOwn(value,key)&&sameValue(value[key],expected[key]));
  };
  function matchReference(raw) {
    if(!state.data)throw new Error("Open a workspace before opening a review reference.");
    if(raw.length>32768)throw new Error("This reference is too large. Paste a copied REEL review reference of at most 32,768 characters.");
    let ref;try{ref=JSON.parse(raw);}catch{throw new Error("Paste a complete JSON review reference copied from REEL.");}
    if(!ref||typeof ref!=="object"||Array.isArray(ref))throw new Error("This is not a REEL review reference.");
    const pair=ref.schema==="reel.workflow-comparison-reference.v1";
    const cueReference=ref.schema==="reel.workflow-cue-reference.v1";
    const common=["project","work_id","source_commit","board_pin","unit_id","scene_id","story_id","display_id","semantic_id","language","cue_span","scene_review_span"];
    const allowed=cueReference?["schema","project","work_id","source_commit","board_pin","cue","selected_context","recording"]:[...common,...(pair?["schema","basis_sha256","versions"]:["version","review_target"])];
    if(Object.keys(ref).some(key=>!allowed.includes(key)))throw new Error("Unsupported reference fields or schema. Use a reference copied from this REEL viewer.");
    if(ref.project!==state.data.project||ref.work_id!==state.data.work_id||ref.source_commit!==state.data.source_commit)throw new Error("This reference belongs to a different project, work or source commit. Open its original workspace.");
    if((pair||cueReference||Object.hasOwn(ref,"board_pin"))&&ref.board_pin!==state.board)throw new Error("The board pin does not match this workspace. Open the original pinned board.");
    if(cueReference)return matchCueReference(ref);
    if(!state.data.languages.some(language=>language.id===ref.language))throw new Error("The reference language is not available in this board.");
    if(pair&&(typeof ref.basis_sha256!=="string"||!/^[a-f0-9]{64}$/.test(ref.basis_sha256)||state.data.format==="spoken"))throw new Error("This picture comparison reference is not supported by this board.");
    const units=state.data.units.filter(unit=>(!Object.hasOwn(ref,"unit_id")||unit.id===ref.unit_id)&&unit.scene_id===ref.scene_id&&unit.story_id===ref.story_id&&unit.display_id===ref.display_id&&unit.semantic_id===ref.semantic_id);
    if(units.length!==1)throw new Error("The referenced item is missing or ambiguous in this board. No substitute was opened.");
    const unit=units[0],visible=unit.versions.filter(version=>!version.language||version.language===ref.language);
    if(unit.spans.length&&!unit.spans.some(span=>span.language===ref.language))throw new Error("The referenced item is not available in that language.");
    const match=value=>{
      const version=visible.find(version=>version.id===value?.id);
      if(!version||!sameValue(value,{id:version.id,designation:version.designation,asset:version.asset}))throw new Error("A referenced version is absent or its exact asset or designation has changed. Refresh the workspace or use its original board; no substitute was opened.");
      return version;
    };
    let left,right;
    if(pair){
      if(!ref.versions||typeof ref.versions!=="object"||Array.isArray(ref.versions)||Object.keys(ref.versions).length!==2||!Object.hasOwn(ref.versions,"a")||!Object.hasOwn(ref.versions,"b"))throw new Error("The comparison must contain exactly two version references.");
      left=match(ref.versions.a);right=match(ref.versions.b);
    }else{left=match(ref.version);}
    if(Object.hasOwn(ref,"review_target")&&!unit.review_targets?.includes(ref.review_target))throw new Error("The panel or lettering target is not declared on this item.");
    const span=unit.spans.find(span=>span.language===ref.language),reviewSpan=unit.review_spans?.find(span=>span.language===ref.language);
    const {version,...expected}=referenceValue(unit,left,span,reviewSpan,ref.review_target,{data:state.data,language:ref.language,pin:state.board});
    // Older single-version copies did not carry unit IDs or board pins. Resolve
    // those only when the full remaining identity and declared clocks are unique.
    for(const key of ["unit_id","board_pin"])if(!Object.hasOwn(ref,key))delete expected[key];
    const actual=Object.fromEntries(Object.entries(ref).filter(([key])=>common.includes(key)||key==="review_target"));
    if(!sameValue(actual,expected))throw new Error("The reference's item or clock context does not match this board. No timing was changed.");
    return {unit,left,right,language:ref.language,target:ref.review_target,basis:ref.basis_sha256};
  }
  function showReference(match) {
    if(match.cue){
      review=null;audio.pause();
      for(const player of $("cue-sheet").querySelectorAll("audio"))player.pause();
      if(state.language!==match.cue.language)state.cue=null;
      state.language=match.cue.language;state.scene=null;$("search").value="";state.query=[];
      showTab(true);render();setCue(match.cue.id);
      // Auditions keep their own media clock. Opening never seeks or plays either recording.
      const key=recordingKey(match.cue,match.candidate);
      const control=[...$("cue-sheet").querySelectorAll("[data-recording]")].find(item=>item.dataset.recording===key);
      const target=control?.querySelector("button");target?.focus();target?.scrollIntoView({block:"center"});return;
    }
    if(match.right){openComparison(match.unit,$("open-reference"),{left:match.left.id,right:match.right.id,language:match.language,basis:match.basis});return;}
    review=null;
    if(state.language!==match.language){audio.pause();state.cue=null;}
    state.language=match.language;state.scene=match.unit.scene_id;state.unit=match.unit.id;
    state.versions.set(match.unit.id,match.left.id);state.collapsed.delete(match.unit.scene_id);
    $("search").value="";state.query=[];showTab(false);render();selectUnit(match.unit);
    const target=$("inspector").querySelector('select[aria-label="Panel or lettering ID"]');
    if(match.target&&target){target.value=match.target;target.dispatchEvent(new Event("change"));target.focus();target.scrollIntoView({block:"center"});}
    else{const title=cards.get(match.unit.id)?.querySelector(".card-title");title?.focus();title?.scrollIntoView({block:"center"});}
  }
  function renderInspector() {
    const name=unitName();
    const unit=state.index.unitById.get(state.unit),root=$("inspector");root.replaceChildren();if(!unit){root.append(node("p","muted",`Choose a ${name} to inspect its versions and cue.`));return;}
    const version=chosen(unit);root.append(node("h2","",unit.display_id),node("p","muted",unit.title));
    if(state.data.format!=="spoken"){root.append(image(version,"preview-button detail-image"));}
    if(version)root.append(node("span",`pill ${version.designation}`,designation(version)));
    root.append(versionButtons(unit));
    if(state.data.format!=="spoken"&&versions(unit).length>1){
      const compare=node("button","browse-button compare-button","Compare versions");compare.id="compare-versions";
      compare.addEventListener("click",()=>openComparison(unit,compare));root.append(compare);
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
        const panelReference=node("div");
        const renderTarget=()=>panelReference.replaceChildren(reviewReference(unit,version,span,review,select.value));
        select.addEventListener("change",renderTarget);
        renderTarget();
        root.append(select,panelReference);
      }
    }
    const details=node("details");details.append(node("summary","","Source & lineage"));const list=node("dl");
    const approvals=(state.data.approvals||[]).filter(a=>a.subject.logical_id===version?.asset.logical_id);
    const recorded=version?.approval_reference || approvals.some(a=>exactSubject(a.subject,version?.asset));
    for(const [label,value] of [["Story",unit.story_id],["Semantic event",unit.semantic_id],["Asset",version?.asset.logical_id],["SHA-256",version?.asset.sha256],["Approval",recorded?"Reference recorded; authority not verified by this viewer.":"No approval reference on this version."]]){if(value){list.append(node("dt","",label),node("dd","",value));}}details.append(list);root.append(details);
    for(const approval of approvals){const exact=exactSubject(approval.subject,version?.asset);list.append(node("dt","",exact?"Approval reference · exact subject, authority unverified":"Approval reference · different subject, does not approve this version"),node("dd","",`${approval.subject.logical_id} · ${approval.subject.sha256}`),node("dt","","Evidence"),node("dd","",`${approval.evidence.logical_id} · ${approval.evidence.sha256}`));}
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
    if(!cue){pendingSeek=null;audio.pause();audio.removeAttribute("src");state.cue=null;$("cue-title").textContent="No cue in this language";$("cue-clock").textContent="";$("markers").replaceChildren();return;}
    const same=state.cue===id && audio.getAttribute("src")===cue.preview;state.cue=id;
    if(!same){pendingSeek=null;audio.pause();if(cue.preview)audio.src=cue.preview;else audio.removeAttribute("src");}
    $("cue-title").textContent=cue.title;$("cue-clock").textContent=`${cue.language.toUpperCase()} · ${cue.sample_rate.toLocaleString()} Hz · ${cue.samples.toLocaleString()} samples`;
    $("audio-status").textContent=state.data.format==="spoken"?"Edition audio · press Play to listen.":cue.preview?"Selected recording · press Play to listen. Source text and clocks remain unchanged.":"No preview declared for this selected recording.";
    const markers=$("markers");markers.replaceChildren();for(const marker of cue.markers){const button=node("button","marker",marker.word);button.dataset.sample=marker.sample;button.title=marker.semantic_id;button.append(node("time","",clock(marker.sample/cue.sample_rate)));button.addEventListener("click",()=>seekCue(marker.sample));markers.append(button);}highlight();
  }
  function highlight(){const cue=activeCue();if(!cue)return;const sample=Math.floor((audio.currentTime||0)*cue.sample_rate);$("playhead").textContent=clock(audio.currentTime||0);
    for(const card of $("storyboard").querySelectorAll(".unit-card")){const unit=state.index.unitById.get(card.dataset.unit);card.classList.toggle("is-playing",!audio.paused&&unit.spans.some(s=>s.language===state.language&&s.cue_id===cue.id&&sample>=s.start_sample&&sample<s.end_sample));}
    const active=cue.markers.filter(m=>m.sample<=sample).at(-1);for(const button of $("markers").children)button.classList.toggle("active",Number(button.dataset.sample)===active?.sample);
  }
  function renderCues() {
    const root = $("cue-sheet");
    root.replaceChildren();
    for (const cue of filteredCues()) {
      const row = node("button", "cue-row");
      row.append(node("strong", "", cue.title), node("small", "", ` · ${clock(cue.samples/cue.sample_rate)}`), node("p", "", cue.text));
      row.addEventListener("click", () => {
        setCue(cue.id);
        $("audio").scrollIntoView({block:"center", behavior:"smooth"});
      });
      row.dataset.cue=cue.id;
      root.append(row,cueReference(cue));

      const candidates = state.index.candidates.get(cue.id)||[];
      for (const candidate of candidates) {
        const audition = node("div", "cue-candidate");
        audition.append(node("strong", "", candidate.label), node("p", "muted", "Unselected recording"));
        if (candidate.preview) {
          const player = node("audio", "");
          player.controls = true;
          player.preload = "none";
          player.src = candidate.preview;
          player.setAttribute("aria-label", candidate.label);
          player.addEventListener("play", () => {
            audio.pause();
            for (const other of root.querySelectorAll("audio")) {
              if (other !== player) other.pause();
            }
          });
          audition.append(player);
        } else {
          audition.append(node("p", "muted", "Recording preview unavailable."));
        }
        audition.append(cueReference(cue,candidate));
        root.append(audition);
      }
    }
    if(!root.children.length)root.append(node("p","browse-empty","No matching cues in this scene and language. Clear the search or choose All scenes."));
  }
  function renderTasks(){const root=$("tasks");root.replaceChildren();for(const [id,task] of Object.entries(state.data.tasks)){const row=node("div","task");row.append(node("span","task-icon",task.state==="retained-recorded"?"◇":"◷"));const text=node("div");text.append(node("strong","",id),node("small","",task.attempt_id||task.code||(state.data.observation_mode==="snapshot"?"Journal not observed in snapshot mode":"Waiting for a journal observation")));row.append(text,node("span",`pill ${task.state==="waiting"?"waiting":""}`,task.label));root.append(row);}if(!root.children.length)root.append(node("p","muted","No workflow journals are attached to this view."));}
  function showTab(cues) {
    $("storyboard").hidden=cues;$("cue-sheet").hidden=!cues;
    $("story-tab").setAttribute("aria-selected",String(!cues));
    $("cue-tab").setAttribute("aria-selected",String(cues));
    $("story-tab").tabIndex=cues?-1:0;$("cue-tab").tabIndex=cues?0:-1;
    $("scene-controls").hidden=cues;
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
    const nav=active.closest("#scenes button"),inspector=$("inspector").contains(active);
    const unitId=card?.dataset.unit||(inspector?state.unit:null),versionId=active.dataset.version;
    const versionIn=root=>[...(root?.querySelectorAll(".version-chip")||[])].find(button=>button.dataset.version===versionId);
    let locate;
    const recording=active.closest("[data-recording]"),cueRow=active.closest(".cue-row");
    if(recording){const key=recording.dataset.recording,tag=active.tagName;locate=()=>[...$("cue-sheet").querySelectorAll("[data-recording]")].find(item=>item.dataset.recording===key)?.querySelector(tag);}
    else if(cueRow){const id=cueRow.dataset.cue;locate=()=>[...$("cue-sheet").querySelectorAll(".cue-row")].find(item=>item.dataset.cue===id);}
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
    return ()=>{(locate()||cards.get(unitId)?.querySelector(".card-title")||$("story-tab")).focus({preventScroll:true});};
  }
  function renderOverview() {
    const data=state.data, root=$("attention-items");
    const focusKey=root.contains(document.activeElement)?document.activeElement.dataset.attention:null;
    root.replaceChildren();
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
      state.unit=unit.id;showTab(false);render();selectUnit(unit);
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
      if(reasons.length)add(`cue:${cue.id}`,cue.title,reasons.join(" · "),kinds,()=>{$("search").value="";state.query=[];state.scene=null;render();showTab(true);setCue(cue.id);audio.focus();audio.scrollIntoView({block:"center"});});
    }
    for(const [id,task] of Object.entries(data.tasks)){
      if(["updating","needs-recovery","unavailable"].includes(task.state))add(`task:${id}`,id,task.label,["observations"],()=>{
        const row=[...$("tasks").children].find(r=>r.querySelector("strong")?.textContent===id);
        if(row){row.tabIndex=-1;row.focus();row.scrollIntoView({block:"center"});}
      });
    }
    const filter=$("review-filter").value;
    attentionItems=allItems.filter(item=>filter==="all"||item.kinds.includes(filter));
    for(const item of attentionItems){
      const button=node("button","attention-item");button.dataset.attention=item.key;
      button.append(node("strong","",item.title),node("span","",item.reason));
      button.addEventListener("click",()=>openReviewItem(item));root.append(button);
    }
    const count=attentionItems.length;
    $("start-review").disabled=!count;$("start-review").textContent=`Review queue (${count})`;
    $("attention-summary").textContent=count?`${count} item${count===1?"":"s"} to review${filter==="all"?"":` · ${allItems.length} total`}`:"No items in this review filter";
    if(!count)root.append(node("p","muted","Choose another review filter to see other items. Media availability and approval authority have not been verified by this overview."));
    if(focusKey)([...root.children].find(b=>b.dataset.attention===focusKey)||$("attention-summary")).focus({preventScroll:true});
    renderReviewNavigation();
  }
  function render(){const restoreFocus=preserveBoardFocus(),data=state.data;indexView();document.title=`${data.title} · REEL`;$("title").textContent=data.title;$("work-id").textContent=data.work_id;$("workspace").replaceChildren(document.createTextNode(data.project),node("small","",data.work_id));$("synthetic").hidden=!data.synthetic;$("source").textContent=`Source ${data.source_commit.slice(0,10)}`;
    $("unit-label").textContent=unitName().toUpperCase()+"S";$("story-tab").textContent=data.format==="spoken"?"Chapters":data.format==="comic"?"Pages":"Storyboard";$("unit-count").textContent=data.units.length;$("cue-count").textContent=data.cues.filter(c=>c.language===state.language).length;$("candidate-count").textContent=data.units.flatMap(versions).filter(v=>v.designation==="candidate").length;$("waiting-count").textContent=Object.values(data.tasks).filter(t=>["waiting","publishing","updating"].includes(t.state)).length;$("workflow-note").textContent=data.observation_mode==="snapshot"?"Live journal observations unavailable in this snapshot":"Tasks awaiting a completed observation";
    const languages=$("language");languages.replaceChildren();for(const language of data.languages){const option=node("option","",language.label);option.value=language.id;option.selected=language.id===state.language;languages.append(option);}
    const scenes=$("scenes");scenes.replaceChildren();for(const scene of [{id:null,title:"All scenes"},...data.scenes]){const button=node("button",state.scene===scene.id?"active":"",scene.title);button.dataset.scene=scene.id||"";button.addEventListener("click",()=>{state.scene=scene.id;render();});scenes.append(button);}
    renderGrid();renderInspector();renderCues();renderTasks();renderOverview();renderBrowseStatus();setCue(state.cue||data.cues.find(c=>c.language===state.language)?.id);updateComparisonStatus();$("open-reference").disabled=false;restoreFocus();
  }
  async function refresh(force=false){const epoch=++state.epoch;try{const response=await fetch("state.json",{cache:"no-store"});if(!response.ok)throw new Error("Workspace observation unavailable");const data=await response.json();if(epoch!==state.epoch)return;
      if(state.board&&state.board!==data.board_pin)throw new Error("Source changed. Reopen the pinned workspace.");if(data.revision<state.revision) return;const changed=!state.data||state.data.basis_sha256!==data.basis_sha256;state.board=data.board_pin;state.revision=data.revision;state.data=data;state.language ||=data.languages[0].id;state.unit ||=data.units[0]?.id;
      const uncertain=Object.values(data.tasks).some(t=>["updating","needs-recovery","unavailable"].includes(t.state));$("connection").classList.toggle("warn",uncertain);$("connection").textContent=data.observation_mode==="snapshot"?"Snapshot view. Reopen to load changes. Live journal observations unavailable.":uncertain?"Connected · Some observations need attention. Existing references remain visible.":"● Connected · Read-only observations update automatically";if(changed||force)render();
    }catch(error){if(epoch!==state.epoch)return;$("connection").classList.add("warn");$("connection").textContent="Disconnected · Last view preserved. Reopen the host if its session expired. Jobs continue independently.";}}
  $("language").addEventListener("change",e=>{audio.pause();review=null;state.language=e.target.value;state.cue=null;render();});$("refresh").addEventListener("click",()=>refresh(true));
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
  $("card-size").addEventListener("change",event=>{$("storyboard").dataset.size=event.target.value;});
  for(const [id,collapsed] of [["expand-scenes",false],["collapse-scenes",true]])$(id).addEventListener("click",()=>{
    if(!state.data)return;
    for(const scene of state.data.scenes)if(!state.scene||state.scene===scene.id){for(const set of [state.collapsed,state.searchCollapsed]){if(collapsed)set.add(scene.id);else set.delete(scene.id);}}
    // Explicit collapse/expand also works during a search.
    for(const group of $("storyboard").children)if(group.tagName==="DETAILS")group.open=!collapsed;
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
    for (const player of $("cue-sheet").querySelectorAll("audio")) player.pause();
  });
  audio.addEventListener("loadedmetadata",()=>{applyPendingSeek();const cue=activeCue();if(cue&&Math.abs(audio.duration-cue.samples/cue.sample_rate)>.1)$("audio-status").textContent="Preview duration differs from the declared take clock. No timing was changed.";});audio.addEventListener("error",()=>{pendingSeek=null;$("audio-status").textContent="Recording preview unavailable. The selected take and its clock are preserved.";});
  refresh();state.poll=setInterval(()=>refresh(),2000);
})();
