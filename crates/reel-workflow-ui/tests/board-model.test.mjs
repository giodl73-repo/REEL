import assert from "node:assert/strict";
import test from "node:test";
import {referenceValue, cueReferenceValue, comparisonReferenceValue, matchReference, recordingKey} from "../src/board-references.mjs";
import {buildViewIndex, createViewIndexCache, boardPage, BOARD_PAGE_SIZE, markerPosition, searchable, matchesSearch} from "../src/board-index.mjs";

const asset=id=>({logical_id:id,sha256:"a".repeat(64),bytes:42,media_type:"audio/wav"});
function fixture(format="film") {
  const cues=["es","en"].map(language=>({id:"opening",semantic_id:"arrival",language,
    title:`${language} cue`,text:language==="es"?"Mañana en el café":"Morning at the harbour",
    selected_take:asset(`voice/${language}`),sample_rate:24000,samples:language==="es"?144000:192000,
    markers:[],preview:`media/${language}`}));
  const unit={id:"unit-1",scene_id:"scene-1",story_id:"story-1",display_id:"C001",semantic_id:"arrival",title:"Sail",
    versions:[{id:"selected",designation:"selected",asset:asset("picture/shared")},
      {id:"spanish",designation:"candidate",language:"es",label:"Spanish lettering",asset:asset("picture/es")}],
    spans:cues.map(c=>({cue_id:c.id,language:c.language,start_sample:0,end_sample:c.samples})),review_targets:["panel-1"]};
  const data={project:"synthetic",work_id:"harbour",source_commit:"b".repeat(40),board_pin:"c".repeat(64),basis_sha256:"d".repeat(64),
    format,tasks:{},languages:[{id:"es"},{id:"en"}],scenes:[{id:"scene-1",title:"Harbour"}],units:[unit],cues,
    cue_candidates:[{cue:{id:"opening",language:"es"},task:"record-es",asset:asset("voice/es/returned"),label:"Audición",preview:"media/audition"}]};
  const context={data,pin:data.board_pin,language:"es"};
  return {data,context,unit,cue:cues[0],candidate:data.cue_candidates[0]};
}
const resolve=(value,context)=>matchReference(JSON.stringify(value),context);

test("selected marker lookup respects boundaries and the last coincident sample",()=>{
  const markers=Object.freeze([0,24,24,24000,48000].map(sample=>Object.freeze({sample})));
  for(const [sample,index] of [[-1,-1],[0,0],[23,0],[24,2],[23999,2],[24000,3],[99999,4]])assert.equal(markerPosition(markers,sample),index);
  assert.equal(markerPosition([],0),-1);
});
test("board pages bound all scenes together and reveal exact off-page targets",()=>{
  const units=Array.from({length:3001},(_,i)=>Object.freeze({id:`item-${i}`,scene_id:`scene-${i%100}`}));
  Object.freeze(units);
  const first=boardPage(units);assert.equal(first.units.length,BOARD_PAGE_SIZE);assert.equal(first.total,3001);
  const target=boardPage(units,0,"item-2999");assert.equal(target.page,49);assert.equal(target.units.at(-1),units[2999]);
  const last=boardPage(units,1000);assert.equal(last.page,50);assert.equal(last.units.length,1);
  assert.equal(boardPage(units,-1).page,0);assert.equal(boardPage([],100).pages,1);
  assert.equal(boardPage(units,NaN).page,0);
  assert.throws(()=>boardPage(units,0,"missing"),/not available/);
});
test("recording identity ignores presentation and object-key order while retaining exact subjects",()=>{
  const {cue,candidate}=fixture();
  const key=recordingKey(cue,candidate);
  assert.equal(recordingKey({...cue,samples:1,selected_take:asset("changed/selection")},{...candidate,label:"Renamed",asset:Object.fromEntries(Object.entries(candidate.asset).reverse())}),key);
  assert.notEqual(recordingKey(cue,{...candidate,task:"other"}),key);
  assert.notEqual(recordingKey(cue,{...candidate,asset:{...candidate.asset,bytes:43}}),key);
  assert.notEqual(recordingKey({...cue,language:"en"},candidate),key);
  assert.notEqual(recordingKey(cue),key);
});
function freeze(value) {
  if(value&&typeof value==="object"){Object.freeze(value);for(const child of Object.values(value))freeze(child);}
  return value;
}

test("picture references resolve the same exact native objects across presentation formats",()=>{
  for(const format of ["film","comic","spoken"]){
    const {context,unit}=fixture(format);freeze(context);
    const ref=referenceValue(unit,unit.versions[0],unit.spans[0],undefined,"panel-1",context);
    const match=resolve(ref,context);
    assert.equal(match.unit,unit);assert.equal(match.left,unit.versions[0]);assert.equal(match.target,"panel-1");
    assert.equal(match.language,"es");assert.equal(ref.board_pin,context.pin);
  }
});

test("comparison origin basis does not substitute for current exact assets or language",()=>{
  const {context,unit}=fixture();freeze(context);
  const ref=comparisonReferenceValue(unit,unit.versions[0],unit.versions[1],{...context,basis:"e".repeat(64)});
  const {a,b}=ref.versions;
  assert.equal(resolve(ref,context).right,unit.versions[1]);
  assert.equal(resolve(ref,context).basis,ref.basis_sha256);
  assert.throws(()=>resolve({...ref,language:"en"},context),/absent|clock context/);
  assert.throws(()=>resolve({...ref,versions:{a,b:{...b,designation:"selected"}}},context),/designation/);
});

test("legacy picture identity is accepted only when unique",()=>{
  const {context,unit,data}=fixture();
  const ref=referenceValue(unit,unit.versions[0],unit.spans[0],undefined,undefined,context);
  delete ref.unit_id;delete ref.board_pin;
  assert.equal(resolve(ref,context).unit,unit);
  data.units.push({...unit,id:"unit-2"});
  assert.throws(()=>resolve(ref,context),/ambiguous/);
});

test("recording references keep selected clock and returned task identity separate",()=>{
  const {context,cue,candidate}=fixture();freeze(context);
  const ref=cueReferenceValue(cue,candidate,context);
  assert.equal(resolve(ref,context).candidate,candidate);
  assert.equal(resolve(cueReferenceValue(cue,undefined,context),context).candidate,undefined);
  for(const changed of [
    {...ref,selected_context:{...ref.selected_context,samples:48000}},
    {...ref,recording:{...ref.recording,task:"record-en"}},
    {...ref,cue:{...ref.cue,language:"en"}},
    {...ref,recording:{...ref.recording,asset:asset("voice/other")}},
  ])assert.throws(()=>resolve(changed,context),/changed|absent/);
  assert.equal(JSON.stringify(ref).includes("preview"),false);
  assert.equal(JSON.stringify(ref).includes(cue.text),false);
});

test("missing and duplicate returned observations are refused",()=>{
  const {context,data,cue,candidate}=fixture();
  const ref=cueReferenceValue(cue,candidate,context);
  data.cue_candidates.push(structuredClone(candidate));
  assert.throws(()=>resolve(ref,context),/ambiguous/);
  data.cue_candidates=[];assert.throws(()=>resolve(ref,context),/absent/);
});

test("reference boundary rejects untrusted transport and malformed or oversized data without I/O",()=>{
  const {context,cue}=fixture();freeze(context);
  const ref=cueReferenceValue(cue,undefined,context);
  for(const value of [null,[],{}, {...ref,preview:"https://example.invalid/audio"},
    {...ref,schema:"future.v9"},{...ref,project:"other"},{...ref,board_pin:"f".repeat(64)},
    {...ref,recording:[]},{...ref,selected_context:{...ref.selected_context,take:null}}]){
    assert.throws(()=>resolve(value,context));
  }
  assert.throws(()=>matchReference("{",context),/complete JSON/);
  assert.throws(()=>matchReference(" ".repeat(32769),context),/too large/);
  assert.throws(()=>matchReference("{}",{data:null}),/Open a workspace/);
});

test("language projections isolate cue clocks, candidates and translated versions",()=>{
  const {data}=fixture();freeze(data);
  const es=buildViewIndex(data,"es"),en=buildViewIndex(data,"en");
  assert.equal(es.cueById.get("opening").samples,144000);
  assert.equal(en.cueById.get("opening").samples,192000);
  assert.equal(es.candidates.get("opening").length,1);assert.equal(en.candidates.size,0);
  assert.ok(matchesSearch(es.unitSearch.get("unit-1"),["spanish","lettering"]));
  assert.ok(!matchesSearch(en.unitSearch.get("unit-1"),["spanish","lettering"]));
  assert.ok(matchesSearch(es.unitSearch.get("unit-1"),["manana","cafe"]));
  assert.ok(!matchesSearch(en.unitSearch.get("unit-1"),["manana"]));
  assert.ok(matchesSearch(en.cueSearch.get("opening"),["c001"]));
  assert.ok(matchesSearch(es.cueSearch.get("opening"),["audicion"]));
  assert.deepEqual([...es.sceneCues.get("scene-1")],["opening"]);
});

test("shared search sources preserve token matching without duplicating linked transcripts",()=>{
  const {data}=fixture();
  data.cues[0].text="Mañana en el café. ".repeat(500);
  data.units=Array.from({length:2048},(_,i)=>({...structuredClone(data.units[0]),id:`unit-${i}`}));
  freeze(data);
  const index=buildViewIndex(data,"es");
  const documents=[...index.unitSearch.values(),...index.cueSearch.values()];
  const stored=[...new Set(documents.flat())].reduce((sum,text)=>sum+text.length,0);
  assert.ok(stored<JSON.stringify(data).length,"Normalized text is shared across documents instead of multiplying the transcript by item count.");
  const query=value=>searchable([value]).split(/\s+/).filter(Boolean);
  for(const terms of ["", "CAFE unit-2047", "SPANISH mañana", "c001 audición", "not-present", "unit-0 unit-2047"]){
    const tokens=query(terms);
    for(const sources of documents){
      assert.equal(matchesSearch(sources,tokens),tokens.every(term=>sources.join(" ").includes(term)));
    }
  }
  assert.ok(matchesSearch(index.unitSearch.get("unit-2047"),query("CAFE unit-2047")));
  assert.ok(!matchesSearch(index.unitSearch.get("unit-0"),query("unit-2047")));
  assert.ok(matchesSearch(index.cueSearch.get("opening"),query("unit-0 unit-2047 audicion")));
  assert.ok(!matchesSearch(index.unitSearch.get("unit-0"),query("audicion")),"Recording candidate labels do not enter picture search.");
});

test("index cache reuses languages only within the current pinned observation",()=>{
  const {data}=fixture();const index=createViewIndexCache();
  const es=index(data,"es"),en=index(data,"en");
  assert.throws(()=>index(data,"unknown"),/not declared/);
  assert.equal(index(structuredClone(data),"es"),es);assert.equal(index(data,"en"),en);
  assert.equal(index(structuredClone(data),"es").review,es.review);
  const next=structuredClone(data);next.basis_sha256="e".repeat(64);next.cues[0].samples++;
  next.cues[0].text="Revised narration";
  next.units[0].versions[1].label="Revised lettering";
  next.cue_candidates[0].label="New recording";
  const updated=index(next,"es");assert.notEqual(updated,es);assert.equal(updated.cueById.get("opening").samples,144001);
  assert.notEqual(updated.review,es.review);
  assert.match(updated.review.items.find(item=>item.versionId==="spanish").title,/Revised lettering/);
  assert.ok(matchesSearch(updated.unitSearch.get("unit-1"),["revised","lettering","narration"]));
  assert.ok(!matchesSearch(updated.unitSearch.get("unit-1"),["manana"]));
  assert.ok(matchesSearch(updated.cueSearch.get("opening"),["new","recording"]));
  assert.ok(!matchesSearch(updated.cueSearch.get("opening"),["audicion"]));
  assert.ok(matchesSearch(es.unitSearch.get("unit-1"),["manana"]));
  assert.notEqual(index(next,"en"),en);
  const pinned={...next,board_pin:"f".repeat(64)};assert.notEqual(index(pinned,"es"),updated);
  // Returning to an old basis builds again; the cache does not retain past observations.
  assert.notEqual(index(data,"es"),es);
});

test("review projections preserve language, queue overlap, declaration scope and observation states across formats",()=>{
  for(const format of ["film","comic","spoken"]){
    const {data,unit}=fixture(format);
    unit.versions[0].preview="media/picture";
    data.units.push({...structuredClone(unit),id:"missing",display_id:"C002",versions:[],spans:[]});
    data.units.push({...structuredClone(unit),id:"english-only",display_id:"C003",spans:[unit.spans[1]],versions:[{...structuredClone(unit.versions[0]),designation:"candidate"}]});
    data.tasks=Object.fromEntries(["waiting","publishing","updating","needs-recovery","unavailable","cancelled","not-observed"].map(state=>[state,{state,label:`Task ${state}`}])) ;
    freeze(data);
    const es=buildViewIndex(data,"es").review,en=buildViewIndex(data,"en").review;
    assert.deepEqual(es.items.map(item=>item.key),["version:unit-1:spanish","unit:missing","cue:opening","task:updating","task:needs-recovery","task:unavailable"]);
    assert.equal(es.filters.get("all"),es.items);
    assert.deepEqual(es.filters.get("candidates").map(item=>item.kind),["version","cue"]);
    assert.deepEqual(es.filters.get("missing").map(item=>item.kind),["version","unit"]);
    assert.equal(es.filters.get("observations").length,3);
    assert.equal(es.filters.get("candidates")[0],es.filters.get("missing")[0]);
    assert.equal(es.waiting,3);assert.equal(es.declaredPreviews,2);assert.equal(es.pictureCandidates,2);
    assert.equal(en.declaredPreviews,3);assert.equal(en.pictureCandidates,1);
    assert.ok(!es.items.some(item=>item.unitId==="english-only"));
    assert.ok(en.items.some(item=>item.unitId==="english-only"));
    assert.ok(!en.items.some(item=>item.versionId==="spanish"||item.kind==="cue"));
    assert.ok(es.items.every(item=>Object.values(item).every(value=>typeof value!=="function")),"Review metadata contains targets, not retained action callbacks.");
    assert.equal(es.items[0].versionId,"spanish");assert.equal(es.items[2].cueId,"opening");assert.equal(es.items[3].taskId,"updating");
  }
});
