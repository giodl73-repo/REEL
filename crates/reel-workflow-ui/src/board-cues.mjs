import {cueReferenceValue, recordingKey} from "./board-references.mjs";
import {boardPage} from "./board-index.mjs";

// Owns cue-sheet DOM and audition players, never the selected recording's clock.
export function createCueSheet({root, pages, tab, playback, selectedAudio, onSelect, onReveal, copyReference, clock}) {
  const document=root.ownerDocument;
  const node=(tag,cls,text)=>{const item=document.createElement(tag);if(cls)item.className=cls;if(text!==undefined)item.textContent=text;return item;};
  const groups=new Map();
  const context=playback.querySelector("p");
  const show=playback.querySelector('[data-action="show"]');
  const toggle=playback.querySelector('[data-action="toggle"]');
  const dismiss=playback.querySelector('[data-action="dismiss"]');
  const empty=node("p","browse-empty","No matching cues in this scene and language. Clear the search or choose All scenes.");
  const previous=pages.querySelector('[data-action="previous"]'),next=pages.querySelector('[data-action="next"]'),position=pages.querySelector("p");
  let active=null,notice="",page=0,pageCount=1,scope=null,current=null;

  function updateVisibility() {
    pages.hidden=root.hidden||!current||pageCount<=1;
    const focused=document.activeElement;
    if((focused===previous||focused===next)&&(focused.disabled||pages.hidden)||focused===position&&pages.hidden){
      (pages.hidden?tab:position).focus({preventScroll:true});
    }
  }

  function updatePlayback() {
    playback.hidden=!active&&!notice;
    show.hidden=toggle.hidden=!active;dismiss.hidden=!!active;
    if(active){
      context.textContent=`${active.player.paused?"Paused":"Playing"} audition · ${active.title.textContent} · Unselected recording. ${active.group.root.hidden?"Outside current page or filters. ":""}Uses its own playback clock.`;
      toggle.textContent=active.player.paused?"Resume audition":"Pause audition";
    }else context.textContent=notice;
    if((document.activeElement===show&&show.hidden)||(document.activeElement===toggle&&toggle.hidden))context.focus({preventScroll:true});
  }
  function retire(record,message) {
    if(!record.player)return;
    if(active===record){active=null;notice=message;}
    record.player.pause();record.player.removeAttribute("src");record.player.load();
    record.player.remove();record.player=null;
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
        if(child.parentNode===parent&&active&&child.contains(active.player)){
          active.player.pause();notice="Audition order changed. Playback paused.";
          active=null;
        }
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
    if(record.preview!==preview){
      retire(record,"The audition preview changed or became ambiguous. Playback paused; no replacement was started.");
      record.preview=preview;record.failed=false;
      if(preview){
        const player=node("audio");record.player=player;
        player.controls=true;player.preload="none";player.src=preview;
        player.addEventListener("play",()=>{
          if(player.paused||record.player!==player||!player.isConnected)return;
          selectedAudio.pause();
          for(const group of groups.values())for(const other of group.auditions.values())if(other.player&&other!==record)other.player.pause();
          active=record;notice="";updatePlayback();
        });
        for(const event of ["pause","ended"])player.addEventListener(event,()=>{if(active===record)updatePlayback();});
        player.addEventListener("error",()=>{
          if(record.player!==player)return;
          record.failed=true;record.status.textContent="Recording preview unavailable.";
          player.pause();
          if(active===record){active=null;notice="Audition preview unavailable. Playback paused; the selected recording is unchanged.";updatePlayback();}
        });
      }
    }
    if(record.player)record.player.setAttribute("aria-label",candidate.label);
    record.status.textContent=ambiguous?"Ambiguous returned recording. Refresh observations before auditioning.":preview&&!record.failed?"Unselected recording":"Recording preview unavailable.";
    updateReference(record,cue,candidate,boardContext);
    record.reference.querySelector("button").disabled=ambiguous||!!record.reference.querySelector("textarea");
    synchronize(record.root,[record.title,record.status,...(record.player?[record.player]:[]),record.reference]);
  }
  function render(options) {
    const {data,pin,index,visible}=options;
    if(scope!==options.scope){page=0;scope=options.scope;}
    current={...options,targetId:undefined};
    const slice=boardPage(visible,page,options.targetId);
    page=slice.page;pageCount=slice.pages;
    const text=`Cues ${slice.total?slice.start+1:0}–${slice.start+slice.units.length} of ${slice.total} · Page ${page+1} of ${pageCount}`;
    if(position.textContent!==text)position.textContent=text;
    previous.disabled=page===0;next.disabled=page===pageCount-1;updateVisibility();
    const visibleIds=new Set(slice.units.map(cue=>cue.id));
    const cueKeys=new Set(index.cues.map(cue=>JSON.stringify([cue.language,cue.id])));
    for(const [key,group] of groups)if(!cueKeys.has(key)){
      for(const record of group.auditions.values())retire(record,"The audition is no longer available in this language or observation. Playback paused; no replacement was started.");
      group.root.remove();groups.delete(key);
    }
    const desired=[];
    for(const cue of index.cues){
      const key=JSON.stringify([cue.language,cue.id]);
      let group=groups.get(key);
      if(!group&&!visibleIds.has(cue.id))continue;
      if(group&&!visibleIds.has(cue.id)&&!group.auditions.size){group.root.remove();groups.delete(key);continue;}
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
        retire(record,"The audition was removed or its exact recording changed. Playback paused; no replacement was started.");
        record.root.remove();group.auditions.delete(id);
      }
      const children=[group.row,group.reference];
      for(const entry of entries){
        let record=group.auditions.get(entry.key);
        if(!record){
          record={root:node("div","cue-candidate"),title:node("strong"),status:node("p","muted"),group,cueId:cue.id};
          record.root.dataset.audition=entry.key;group.auditions.set(entry.key,record);
        }
        updateAudition(record,cue,entry.candidate,entry.ambiguous,{data,pin});children.push(record.root);
      }
      // Retain already-instantiated auditions across pages/filters, including
      // paused players. Ordinary off-page cue rows do not accumulate as history.
      if(group.root.hidden&&!group.auditions.size){group.root.remove();groups.delete(key);continue;}
      synchronize(group.root,children);desired.push(group.root);
    }
    if(!visible.length)desired.push(empty);
    synchronize(root,desired);updatePlayback();
  }
  show.addEventListener("click",()=>{
    if(!active)return;
    onReveal(active.cueId);
    active?.player.focus();active?.player.scrollIntoView({block:"center"});
  });
  toggle.addEventListener("click",async()=>{
    const player=active?.player;if(!player)return;
    if(!player.paused){player.pause();return;}
    try{await player.play();}catch{
      if(active?.player===player){active=null;notice="Audition could not start. Use the recording controls to retry.";updatePlayback();}
    }
  });
  dismiss.addEventListener("click",()=>{notice="";updatePlayback();onReveal();});
  for(const [button,delta] of [[previous,-1],[next,1]])button.addEventListener("click",()=>{
    if(!current)return;
    page+=delta;render(current);root.scrollIntoView({block:"start"});
  });
  function reveal(cueId){if(current)render({...current,targetId:cueId});}
  function pauseAll(){for(const group of groups.values())for(const record of group.auditions.values())record.player?.pause();}
  return {render,pauseAll,reveal,updateVisibility};
}
