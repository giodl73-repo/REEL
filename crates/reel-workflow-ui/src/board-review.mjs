// Derived review metadata only. Actions resolve current IDs at the UI boundary;
// this projection owns no callbacks, DOM, media clocks or review decisions.
export function buildReviewProjection(data,language,units,cues,candidates) {
  const items=[];
  let declaredPreviews=cues.filter(cue=>cue.preview).length;
  const visibleVersions=unit=>unit.versions.filter(version=>!version.language||version.language===language);
  const add=(key,title,reason,kinds,target)=>items.push({key,title,reason,kinds,...target});
  for(const unit of units){
    const versions=visibleVersions(unit);
    declaredPreviews+=versions.filter(version=>version.preview).length;
    if(!versions.length)add(`unit:${unit.id}`,unit.display_id,"No version in this language",["missing"],{kind:"unit",unitId:unit.id});
    for(const version of versions){
      const reasons=[],kinds=[];
      if(version.designation==="candidate"){reasons.push("Unselected candidate");kinds.push("candidates");}
      if(!version.preview){reasons.push("No preview declared");kinds.push("missing");}
      if(reasons.length)add(`version:${unit.id}:${version.id}`,`${unit.display_id} · ${version.label}`,reasons.join(" · "),kinds,{kind:"version",unitId:unit.id,versionId:version.id});
    }
  }
  for(const cue of cues){
    const count=(candidates.get(cue.id)||[]).length,reasons=[],kinds=[];
    if(!cue.preview){reasons.push("No selected recording preview declared");kinds.push("missing");}
    if(count){reasons.push(`${count} unselected recording${count===1?"":"s"}`);kinds.push("candidates");}
    if(reasons.length)add(`cue:${cue.id}`,cue.title,reasons.join(" · "),kinds,{kind:"cue",cueId:cue.id});
  }
  let waiting=0;
  for(const [id,task] of Object.entries(data.tasks)){
    if(["waiting","publishing","updating"].includes(task.state))waiting++;
    if(["updating","needs-recovery","unavailable"].includes(task.state))add(`task:${id}`,id,task.label,["observations"],{kind:"task",taskId:id});
  }
  // The header counts versions across every declared unit in this language,
  // while overview items follow the language-local unit/span projection.
  let pictureCandidates=0;
  for(const unit of data.units)for(const version of visibleVersions(unit))if(version.designation==="candidate")pictureCandidates++;
  const filters=new Map([["all",items]]);
  for(const kind of ["candidates","missing","observations"])filters.set(kind,items.filter(item=>item.kinds.includes(kind)));
  return {items,filters,declaredPreviews,pictureCandidates,waiting};
}
