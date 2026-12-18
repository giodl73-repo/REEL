import {recordingKey} from "./board-references.mjs";

// One resident audition owns its media clock independently of cue-row lifetime.
// History stores only recent positions, scoped to exact current recordings.
export function createAuditionPlayback({document, playback, selectedAudio, onReveal, onChange}) {
  const context=playback.querySelector("p"),show=playback.querySelector('[data-action="show"]');
  const toggle=playback.querySelector('[data-action="toggle"]'),dismiss=playback.querySelector('[data-action="dismiss"]');
  const positions=new Map(),failed=new Map();
  let index=null,entries=new Map(),resident=null,notice="",outside=false;

  function update() {
    playback.hidden=!resident&&!notice;
    show.hidden=toggle.hidden=!resident;dismiss.hidden=!!resident;
    if(resident){
      context.textContent=`${resident.player.paused?"Paused":"Playing"} audition · ${resident.entry.label} · Unselected recording. ${outside?"Outside current page or filters. ":""}Uses its own playback clock. ${notice}`;
      toggle.textContent=resident.player.paused?"Resume audition":"Pause audition";
    }else context.textContent=notice;
    if((document.activeElement===show&&show.hidden)||(document.activeElement===toggle&&toggle.hidden))context.focus({preventScroll:true});
  }
  function remember(record) {
    // A pending metadata load must not overwrite an already saved seek position.
    const time=record.player.readyState?record.player.currentTime:record.position;
    if(!Number.isFinite(time)||time<0)return;
    positions.delete(record.key);positions.set(record.key,{preview:record.preview,time});
    if(positions.size>128)positions.delete(positions.keys().next().value);
  }
  function release(message,save=false) {
    const record=resident;if(!record)return;
    if(save)remember(record);else positions.delete(record.key);
    resident=null;
    const focused=document.activeElement===record.player;
    record.player.pause();record.player.removeAttribute("src");record.player.load();record.player.remove();
    notice=message;
    if(focused)context.focus({preventScroll:true});
  }
  function reconcile(nextIndex) {
    if(index===nextIndex)return;
    index=nextIndex;entries=new Map();
    const cues=new Set();
    for(const cue of index.cues){
      cues.add(JSON.stringify([cue.language,cue.id]));
      for(const candidate of index.candidates.get(cue.id)||[]){
        const key=recordingKey(cue,candidate),previous=entries.get(key);
        entries.set(key,{cueId:cue.id,language:cue.language,label:candidate.label,preview:candidate.preview,ambiguous:!!previous});
      }
    }
    for(const [key,value] of positions){
      const entry=entries.get(key);
      if(!entry||entry.ambiguous||!entry.preview||entry.preview!==value.preview)positions.delete(key);
    }
    for(const [key,preview] of failed)if(entries.get(key)?.preview!==preview)failed.delete(key);
    if(resident){
      const entry=entries.get(resident.key);
      if(!cues.has(JSON.stringify([resident.entry.language,resident.entry.cueId])))
        release("The audition is no longer available in this language or observation. Playback paused; no replacement was started.");
      else if(!entry)release("The audition was removed or its exact recording changed. Playback paused; no replacement was started.");
      else if(entry.ambiguous||!entry.preview||entry.preview!==resident.preview)
        release("The audition preview changed or became ambiguous. Playback paused; no replacement was started.");
      else resident.entry=entry;
    }
  }
  async function start(key) {
    const entry=entries.get(key);
    if(!entry||entry.ambiguous||!entry.preview)return;
    if(!resident||resident.key!==key){
      release("",true);
      const player=document.createElement("audio"),position=positions.get(key)?.time||0;
      const record={key,entry,preview:entry.preview,player,position};resident=record;
      player.controls=true;player.preload="none";player.src=entry.preview;
      player.setAttribute("aria-label",entry.label);
      player.addEventListener("loadedmetadata",()=>{
        if(resident!==record)return;
        if(position)player.currentTime=Math.min(position,Number.isFinite(player.duration)?player.duration:position);
      },{once:true});
      player.addEventListener("play",()=>{
        if(resident!==record||player.paused||!player.isConnected)return;
        selectedAudio.pause();notice="";update();
      });
      for(const event of ["pause","ended"])player.addEventListener(event,()=>{
        if(resident===record){remember(record);update();}
      });
      player.addEventListener("error",()=>{
        if(resident!==record)return;
        failed.set(key,entry.preview);release("Audition preview unavailable. Playback paused; the selected recording is unchanged.");
        onChange();
      });
      failed.delete(key);notice="";onChange();
    }
    const record=resident;
    try{await record.player.play();}catch{
      if(resident===record){notice="Audition could not start. Use the recording controls to retry.";update();}
    }
  }
  show.addEventListener("click",()=>{
    if(!resident)return;
    onReveal(resident.entry.cueId);
    resident?.player.focus();resident?.player.scrollIntoView({block:"center"});
  });
  toggle.addEventListener("click",()=>{
    if(!resident)return;
    if(resident.player.paused)start(resident.key);else resident.player.pause();
  });
  dismiss.addEventListener("click",()=>{notice="";update();onReveal();});
  return {
    reconcile,start,
    player:key=>resident?.key===key?resident.player:null,
    cueId:()=>resident?.entry.cueId,
    label:key=>failed.has(key)?"Retry audition":positions.has(key)?"Resume audition":"Listen to audition",
    failed:key=>failed.has(key),
    pause:()=>resident?.player.pause(),
    update(visibleIds){
      outside=!!resident&&!visibleIds.has(resident.entry.cueId);
      if(resident)resident.player.setAttribute("aria-label",resident.entry.label);
      update();
    },
    pauseForReorder(){if(resident){resident.player.pause();notice="Audition order changed. Playback paused.";update();}},
  };
}
