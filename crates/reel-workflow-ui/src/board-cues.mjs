import {cueReferenceValue, recordingKey} from "./board-references.mjs";
import {boardPage} from "./board-index.mjs";
import {createAuditionPlayback} from "./board-auditions.mjs";

// Owns bounded cue-sheet DOM; audition lifetime is independent of page rows.
export function createCueSheet({root, pages, tab, playback, selectedAudio, onSelect, onReveal, copyReference, clock}) {
  const document=root.ownerDocument;
  const node=(tag,cls,text)=>{const item=document.createElement(tag);if(cls)item.className=cls;if(text!==undefined)item.textContent=text;return item;};
  const groups=new Map();
  const empty=node("p","browse-empty","No matching cues in this scene and language. Clear the search or choose All scenes.");
  const previous=pages.querySelector('[data-action="previous"]'),next=pages.querySelector('[data-action="next"]'),position=pages.querySelector("p");
  let page=0,pageCount=1,scope=null,current=null;
  const auditions=createAuditionPlayback({document,playback,selectedAudio,onReveal,onChange:()=>{if(current)render(current);}});

  function updateVisibility() {
    pages.hidden=root.hidden||!current||pageCount<=1;
    const focused=document.activeElement;
    if((focused===previous||focused===next)&&(focused.disabled||pages.hidden)||focused===position&&pages.hidden){
      (pages.hidden?tab:position).focus({preventScroll:true});
    }
  }

  function synchronize(parent,desired) {
    const keep=new Set(desired);
    for(const child of [...parent.children])if(!keep.has(child))child.remove();
    let cursor=parent.firstElementChild;
    for(const child of desired){
      if(child===cursor){cursor=cursor.nextElementSibling;continue;}
      if(child.parentNode===parent&&parent.moveBefore)parent.moveBefore(child,cursor);
      else{
        // Older browsers may interrupt media when moving a connected subtree.
        // Never silently restart it or claim that playback continued.
        if(child.parentNode===parent&&child.contains(root.querySelector("audio")))auditions.pauseForReorder();
        parent.insertBefore(child,cursor);
      }
    }
  }
  function updateReference(record,cue,candidate,boardContext) {
    const value=cueReferenceValue(cue,candidate,boardContext),signature=JSON.stringify(value);
    if(signature===record.referenceSignature)return;
    const control=copyReference(value,candidate?"Copy audition reference":"Copy selected take reference","Recording reference copied.","Recording reference");
    control.dataset.recording=recordingKey(cue,candidate);
    if(record.reference)record.reference.replaceWith(control);
    record.reference=control;record.referenceSignature=signature;
  }
  function makeGroup(cue) {
    const group={root:node("div","cue-group"),row:node("button","cue-row"),title:node("strong"),duration:node("small"),text:node("p"),auditions:new Map()};
    group.row.dataset.cue=cue.id;
    group.row.append(group.title,group.duration,group.text);
    group.row.addEventListener("click",()=>onSelect(cue.id));
    return group;
  }
  function updateAudition(record,cue,candidate,ambiguous,boardContext) {
    record.title.textContent=candidate.label;
    const preview=ambiguous?null:candidate.preview;
    const key=recordingKey(cue,candidate),player=auditions.player(key);
    record.listen.textContent=auditions.label(key);record.listen.disabled=!preview;
    record.status.textContent=ambiguous?"Ambiguous returned recording. Refresh observations before auditioning.":preview&&!auditions.failed(key)?"Unselected recording":"Recording preview unavailable.";
    updateReference(record,cue,candidate,boardContext);
    record.reference.querySelector("button").disabled=ambiguous||!!record.reference.querySelector("textarea");
    synchronize(record.root,[record.title,record.status,player||record.listen,record.reference]);
  }
  function render(options) {
    const {data,pin,index,visible}=options;
    if(scope!==options.scope){page=0;scope=options.scope;}
    current={...options,targetId:undefined};
    auditions.reconcile(index);
    const slice=boardPage(visible,page,options.targetId);
    page=slice.page;pageCount=slice.pages;
    const text=`Cues ${slice.total?slice.start+1:0}–${slice.start+slice.units.length} of ${slice.total} · Page ${page+1} of ${pageCount}`;
    if(position.textContent!==text)position.textContent=text;
    previous.disabled=page===0;next.disabled=page===pageCount-1;updateVisibility();
    const visibleIds=new Set(slice.units.map(cue=>cue.id));
    const cueKeys=new Set(index.cues.map(cue=>JSON.stringify([cue.language,cue.id])));
    for(const [key,group] of groups)if(!cueKeys.has(key)){
      group.root.remove();groups.delete(key);
    }
    const desired=[];
    for(const cue of index.cues){
      const key=JSON.stringify([cue.language,cue.id]);
      let group=groups.get(key);
      if(!group&&!visibleIds.has(cue.id))continue;
      if(group&&!visibleIds.has(cue.id)&&auditions.cueId()!==cue.id){group.root.remove();groups.delete(key);continue;}
      if(!group){group=makeGroup(cue);groups.set(key,group);}
      group.root.hidden=!visibleIds.has(cue.id);
      group.title.textContent=cue.title;group.duration.textContent=` · ${clock(cue.samples/cue.sample_rate)}`;group.text.textContent=cue.text;
      updateReference(group,cue,undefined,{data,pin});
      const candidates=index.candidates.get(cue.id)||[],counts=new Map(),ordinals=new Map();
      for(const candidate of candidates){const id=recordingKey(cue,candidate);counts.set(id,(counts.get(id)||0)+1);}
      const entries=candidates.map(candidate=>{
        const id=recordingKey(cue,candidate),ordinal=ordinals.get(id)||0;ordinals.set(id,ordinal+1);
        return {key:JSON.stringify([id,ordinal]),candidate,ambiguous:counts.get(id)>1};
      });
      const keys=new Set(entries.map(entry=>entry.key));
      for(const [id,record] of group.auditions)if(!keys.has(id)){
        record.root.remove();group.auditions.delete(id);
      }
      const children=[group.row,group.reference];
      for(const entry of entries){
        if(group.root.hidden&&!auditions.player(recordingKey(cue,entry.candidate)))continue;
        let record=group.auditions.get(entry.key);
        if(!record){
          record={root:node("div","cue-candidate"),title:node("strong"),status:node("p","muted"),listen:node("button","secondary")};
          const key=recordingKey(cue,entry.candidate);
          record.listen.addEventListener("click",()=>{const focused=document.activeElement===record.listen;auditions.start(key);if(focused)auditions.player(key)?.focus({preventScroll:true});});
          record.root.dataset.audition=entry.key;group.auditions.set(entry.key,record);
        }
        updateAudition(record,cue,entry.candidate,entry.ambiguous,{data,pin});children.push(record.root);
      }
      // Only the resident audition's group survives outside the current page.
      // Drop other candidate row records as well as their detached DOM.
      if(group.root.hidden)for(const [id,record] of group.auditions)if(!children.includes(record.root))group.auditions.delete(id);
      synchronize(group.root,children);desired.push(group.root);
    }
    if(!visible.length)desired.push(empty);
    synchronize(root,desired);auditions.update(visibleIds);
  }
  for(const [button,delta] of [[previous,-1],[next,1]])button.addEventListener("click",()=>{
    if(!current)return;
    page+=delta;render(current);root.scrollIntoView({block:"start"});
  });
  function reveal(cueId){if(current)render({...current,targetId:cueId});}
  function pauseAll(){auditions.pause();}
  return {render,pauseAll,reveal,updateVisibility};
}
