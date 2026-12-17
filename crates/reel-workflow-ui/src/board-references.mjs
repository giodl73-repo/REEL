// Exact private review context over sanitized board metadata. No DOM, I/O or selection writes.
export const recordingKey=(cue,candidate)=>{
  const asset=candidate?.asset||cue.selected_take;
  return JSON.stringify([cue.language,cue.id,cue.semantic_id,candidate?"candidate":"selected",candidate?.task,
    asset.logical_id,asset.sha256,asset.bytes,asset.media_type]);
};
export function referenceValue(unit, version, span, review, target, context) {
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
export function cueReferenceValue(cue, candidate, {data,pin}) {
  return {
    schema:"reel.workflow-cue-reference.v1",
    project:data.project,work_id:data.work_id,source_commit:data.source_commit,board_pin:pin,
    cue:{id:cue.id,semantic_id:cue.semantic_id,language:cue.language},
    selected_context:{take:cue.selected_take,sample_rate:cue.sample_rate,samples:cue.samples},
    recording:candidate?{designation:"candidate",asset:candidate.asset,task:candidate.task}:{designation:"selected",asset:cue.selected_take},
  };
}
export function comparisonReferenceValue(unit, left, right, context) {
  const span=unit.spans.find(item=>item.language===context.language);
  const review=unit.review_spans?.find(item=>item.language===context.language);
  const {version:a,...identity}=referenceValue(unit,left,span,review,undefined,context);
  const {version:b}=referenceValue(unit,right,span,review,undefined,context);
  return {schema:"reel.workflow-comparison-reference.v1",...identity,board_pin:context.pin,basis_sha256:context.basis,versions:{a,b}};
}
function matchCueReference(ref, context) {
  const {data}=context;
  const cues=data.cues.filter(cue=>sameValue(ref.cue,{id:cue.id,semantic_id:cue.semantic_id,language:cue.language}));
  if(cues.length!==1)throw new Error("The referenced cue is missing or ambiguous in this board. No substitute was opened.");
  const cue=cues[0];
  let candidate;
  if(ref.recording?.designation==="candidate"){
    const candidates=data.cue_candidates.filter(item=>item.cue.id===cue.id&&item.cue.language===cue.language&&sameValue(ref.recording,{designation:"candidate",asset:item.asset,task:item.task}));
    if(candidates.length!==1)throw new Error("The referenced audition is absent, changed or ambiguous. No substitute was opened.");
    candidate=candidates[0];
  }
  if(!sameValue(ref,cueReferenceValue(cue,candidate,context)))throw new Error("The recording reference or selected clock context has changed. No timing was changed.");
  return {cue,candidate};
}
const sameValue=(value,expected)=>{
  if(!expected||typeof expected!=="object")return value===expected;
  return !!value&&typeof value==="object"&&!Array.isArray(value)&&Object.keys(value).length===Object.keys(expected).length&&Object.keys(expected).every(key=>Object.hasOwn(value,key)&&sameValue(value[key],expected[key]));
};
export function matchReference(raw, context) {
  const {data,pin}=context;
  if(!data)throw new Error("Open a workspace before opening a review reference.");
  if(raw.length>32768)throw new Error("This reference is too large. Paste a copied REEL review reference of at most 32,768 characters.");
  let ref;try{ref=JSON.parse(raw);}catch{throw new Error("Paste a complete JSON review reference copied from REEL.");}
  if(!ref||typeof ref!=="object"||Array.isArray(ref))throw new Error("This is not a REEL review reference.");
  const pair=ref.schema==="reel.workflow-comparison-reference.v1";
  const cueReference=ref.schema==="reel.workflow-cue-reference.v1";
  const common=["project","work_id","source_commit","board_pin","unit_id","scene_id","story_id","display_id","semantic_id","language","cue_span","scene_review_span"];
  const allowed=cueReference?["schema","project","work_id","source_commit","board_pin","cue","selected_context","recording"]:[...common,...(pair?["schema","basis_sha256","versions"]:["version","review_target"])];
  if(Object.keys(ref).some(key=>!allowed.includes(key)))throw new Error("Unsupported reference fields or schema. Use a reference copied from this REEL viewer.");
  if(ref.project!==data.project||ref.work_id!==data.work_id||ref.source_commit!==data.source_commit)throw new Error("This reference belongs to a different project, work or source commit. Open its original workspace.");
  if((pair||cueReference||Object.hasOwn(ref,"board_pin"))&&ref.board_pin!==pin)throw new Error("The board pin does not match this workspace. Open the original pinned board.");
  if(cueReference)return matchCueReference(ref,context);
  if(!data.languages.some(language=>language.id===ref.language))throw new Error("The reference language is not available in this board.");
  if(pair&&(typeof ref.basis_sha256!=="string"||!/^[a-f0-9]{64}$/.test(ref.basis_sha256)||data.format==="spoken"))throw new Error("This picture comparison reference is not supported by this board.");
  const units=data.units.filter(unit=>(!Object.hasOwn(ref,"unit_id")||unit.id===ref.unit_id)&&unit.scene_id===ref.scene_id&&unit.story_id===ref.story_id&&unit.display_id===ref.display_id&&unit.semantic_id===ref.semantic_id);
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
  const {version,...expected}=referenceValue(unit,left,span,reviewSpan,ref.review_target,{data,language:ref.language,pin});
  // Older single-version copies did not carry unit IDs or board pins. Resolve
  // those only when the full remaining identity and declared clocks are unique.
  for(const key of ["unit_id","board_pin"])if(!Object.hasOwn(ref,key))delete expected[key];
  const actual=Object.fromEntries(Object.entries(ref).filter(([key])=>common.includes(key)||key==="review_target"));
  if(!sameValue(actual,expected))throw new Error("The reference's item or clock context does not match this board. No timing was changed.");
  return {unit,left,right,language:ref.language,target:ref.review_target,basis:ref.basis_sha256};
}
