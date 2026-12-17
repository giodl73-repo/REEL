import {buildReviewProjection} from "./board-review.mjs";

// Derived, language-local query data. Assets and clocks remain board-owned.
export const BOARD_PAGE_SIZE=60;
// Native cue markers are ordered by sample. Preserve the last marker at a tie,
// matching the selected recording's existing sample-clock highlighting rule.
export function markerPosition(markers,sample) {
  let low=0,high=markers.length;
  while(low<high){const middle=Math.floor((low+high)/2);if(markers[middle].sample<=sample)low=middle+1;else high=middle;}
  return low-1;
}
export function boardPage(units,requested=0,targetId) {
  const pages=Math.max(1,Math.ceil(units.length/BOARD_PAGE_SIZE));
  let page=Number.isSafeInteger(requested)?Math.max(0,Math.min(requested,pages-1)):0;
  if(targetId!==undefined){
    const position=units.findIndex(unit=>unit.id===targetId);
    if(position<0)throw new RangeError("The referenced item is not available in this board view.");
    page=Math.floor(position/BOARD_PAGE_SIZE);
  }
  const start=page*BOARD_PAGE_SIZE;
  return {page,pages,total:units.length,start,units:units.slice(start,start+BOARD_PAGE_SIZE)};
}
export const searchable = values => values.filter(v=>v!=null).join(" ").normalize("NFKD").replace(/\p{M}/gu,"").toLowerCase();
// Queries contain whitespace-delimited tokens. Each token may match a different
// source; sharing those normalized strings avoids copying a transcript per item.
export const matchesSearch = (sources,terms) => terms.every(term=>sources.some(text=>text.includes(term)));
const visibleVersions=(unit,language)=>unit.versions.filter(version=>!version.language||version.language===language);
export function buildViewIndex(data,language) {
  const cues=data.cues.filter(c=>c.language===language);
  const units=data.units.filter(u=>!u.spans.length||u.spans.some(s=>s.language===language));
  const index={basis:data.basis_sha256,language,units,cues,unitById:new Map(data.units.map(u=>[u.id,u])),cueById:new Map(cues.map(c=>[c.id,c])),sceneUnits:new Map(),sceneCues:new Map(),unitSearch:new Map(),cueSearch:new Map(),candidates:new Map()};
  const scenes=new Map(data.scenes.map(s=>[s.id,s]));
  const cueFields=c=>[c.id,c.semantic_id,c.title,c.text];
  const unitFields=u=>[u.id,u.display_id,u.story_id,u.semantic_id,u.title,scenes.get(u.scene_id)?.title,u.scene_id,...visibleVersions(u,language).flatMap(v=>[v.id,v.label,v.asset.logical_id])];
  const cueText=new Map(cues.map(cue=>[cue.id,searchable(cueFields(cue))]));
  const unitText=new Map(units.map(unit=>[unit.id,searchable(unitFields(unit))]));
  const cueUnits=new Map();
  for(const unit of units){
    if(!index.sceneUnits.has(unit.scene_id))index.sceneUnits.set(unit.scene_id,[]);
    index.sceneUnits.get(unit.scene_id).push(unit);
    const linked=unit.spans.filter(s=>s.language===language).map(s=>index.cueById.get(s.cue_id)).filter(Boolean);
    index.unitSearch.set(unit.id,[unitText.get(unit.id),...linked.map(cue=>cueText.get(cue.id))]);
    for(const cue of linked){
      if(!index.sceneCues.has(unit.scene_id))index.sceneCues.set(unit.scene_id,new Set());
      index.sceneCues.get(unit.scene_id).add(cue.id);
      if(!cueUnits.has(cue.id))cueUnits.set(cue.id,[]);
      cueUnits.get(cue.id).push(unit);
    }
  }
  for(const candidate of data.cue_candidates){
    if(candidate.cue.language!==language)continue;
    if(!index.candidates.has(candidate.cue.id))index.candidates.set(candidate.cue.id,[]);
    index.candidates.get(candidate.cue.id).push(candidate);
  }
  for(const cue of cues)index.cueSearch.set(cue.id,[cueText.get(cue.id),...(cueUnits.get(cue.id)||[]).map(unit=>unitText.get(unit.id)),...(index.candidates.get(cue.id)||[]).map(c=>searchable([c.label]))]);
  index.review=buildReviewProjection(data,language,units,cues,index.candidates);
  return index;
}

// Keep only the current board observation. Switching language can reuse its
// projection; any new basis or pinned board drops every prior projection.
export function createViewIndexCache() {
  let basis, pin;
  const languages=new Map();
  return (data,language)=>{
    if(!data.languages.some(item=>item.id===language))throw new RangeError("Language is not declared on this board.");
    if(basis!==data.basis_sha256||pin!==data.board_pin){
      languages.clear();basis=data.basis_sha256;pin=data.board_pin;
    }
    if(!languages.has(language))languages.set(language,buildViewIndex(data,language));
    return languages.get(language);
  };
}
