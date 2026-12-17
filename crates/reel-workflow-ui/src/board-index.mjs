// Derived, language-local query data. Assets and clocks remain board-owned.
export const searchable = values => values.filter(v=>v!=null).join(" ").normalize("NFKD").replace(/\p{M}/gu,"").toLowerCase();
const visibleVersions=(unit,language)=>unit.versions.filter(version=>!version.language||version.language===language);
export function buildViewIndex(data,language) {
  const cues=data.cues.filter(c=>c.language===language);
  const units=data.units.filter(u=>!u.spans.length||u.spans.some(s=>s.language===language));
  const index={basis:data.basis_sha256,language,units,cues,unitById:new Map(data.units.map(u=>[u.id,u])),cueById:new Map(cues.map(c=>[c.id,c])),sceneUnits:new Map(),sceneCues:new Map(),unitSearch:new Map(),cueSearch:new Map(),candidates:new Map()};
  const scenes=new Map(data.scenes.map(s=>[s.id,s]));
  const cueFields=c=>[c.id,c.semantic_id,c.title,c.text];
  const unitFields=u=>[u.id,u.display_id,u.story_id,u.semantic_id,u.title,scenes.get(u.scene_id)?.title,u.scene_id,...visibleVersions(u,language).flatMap(v=>[v.id,v.label,v.asset.logical_id])];
  const cueUnits=new Map();
  for(const unit of units){
    if(!index.sceneUnits.has(unit.scene_id))index.sceneUnits.set(unit.scene_id,[]);
    index.sceneUnits.get(unit.scene_id).push(unit);
    const linked=unit.spans.filter(s=>s.language===language).map(s=>index.cueById.get(s.cue_id)).filter(Boolean);
    index.unitSearch.set(unit.id,searchable([...unitFields(unit),...linked.flatMap(cueFields)]));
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
  for(const cue of cues)index.cueSearch.set(cue.id,searchable([...cueFields(cue),...(cueUnits.get(cue.id)||[]).flatMap(unitFields),...(index.candidates.get(cue.id)||[]).map(c=>c.label)]));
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
