import {boardPage, BOARD_PAGE_SIZE, markerPosition} from "./board-index.mjs";

// Owns selected-cue marker navigation. Revealing a page never seeks or plays;
// only an explicit marker click passes its current sample to the UI boundary.
export function createMarkerStrip({root,pages,fallback,onSeek,clock}) {
  const document=root.ownerDocument,buttons=new Map();
  const previous=pages.querySelector('[data-action="previous"]'),next=pages.querySelector('[data-action="next"]'),show=pages.querySelector('[data-action="current"]'),status=pages.querySelector("p");
  let cue=null,identity=null,signature=null,page=0,sample=0,active=-1;
  const text=(node,value)=>{if(node.textContent!==value)node.textContent=value;};
  function restoreFocus(focused) {
    if(focused&&(root.contains(focused)||pages.contains(focused)||!focused.isConnected)&&(!focused.isConnected||focused.disabled||focused.closest("[hidden]"))){
      (pages.hidden?fallback:status).focus({preventScroll:true});
    }else if(root.contains(focused)&&document.activeElement!==focused){
      focused.focus({preventScroll:true});
    }
  }
  function highlight(value) {
    sample=value;active=markerPosition(cue?.markers||[],sample);
    const marker=cue?.markers[active];
    for(const record of buttons.values())record.button.classList.toggle("active",!!marker&&Number(record.button.dataset.sample)===marker.sample);
    const focused=document.activeElement;
    show.hidden=active<0||Math.floor(active/BOARD_PAGE_SIZE)===page;
    if(marker)show.title=`${marker.word} · ${clock(marker.sample/cue.sample_rate)}`;
    restoreFocus(focused);
  }
  function render() {
    const focused=document.activeElement,slice=boardPage(cue?.markers||[],page),desired=[],keys=new Set();
    page=slice.page;
    pages.hidden=slice.pages<=1;
    previous.disabled=page===0;next.disabled=page===slice.pages-1;
    text(status,`Markers ${slice.total?slice.start+1:0}–${slice.start+slice.units.length} of ${slice.total} · Page ${page+1} of ${slice.pages}`);
    for(const marker of slice.units){
      const id=marker.semantic_id;keys.add(id);let record=buttons.get(id);
      if(!record){
        const button=document.createElement("button"),label=document.createTextNode(""),time=document.createElement("time");
        button.className="marker";button.append(label,time);record={button,label,time};buttons.set(id,record);
        button.addEventListener("click",()=>{const current=cue?.markers.find(item=>item.semantic_id===id);if(current&&cue.preview)onSeek(current.sample);});
      }
      record.label.nodeValue=marker.word;text(record.time,clock(marker.sample/cue.sample_rate));
      record.button.dataset.sample=marker.sample;record.button.title=id;record.button.disabled=!cue.preview;
      desired.push(record.button);
    }
    for(const [id,record] of buttons)if(!keys.has(id)){record.button.remove();buttons.delete(id);}
    let cursor=root.firstElementChild;
    for(const button of desired){if(button===cursor){cursor=cursor.nextElementSibling;continue;}if(button.parentNode===root&&root.moveBefore)root.moveBefore(button,cursor);else root.insertBefore(button,cursor);}
    highlight(sample);restoreFocus(focused);
  }
  function update(value) {
    const nextIdentity=value?JSON.stringify([value.language,value.id,value.semantic_id]):null;
    const nextSignature=value?JSON.stringify([nextIdentity,value.sample_rate,!!value.preview,value.markers]):null;
    const focused=document.activeElement;
    if(identity!==nextIdentity){page=0;sample=0;root.replaceChildren();buttons.clear();}
    cue=value;identity=nextIdentity;
    if(signature===nextSignature)return;
    signature=nextSignature;render();restoreFocus(focused);
  }
  for(const [button,delta] of [[previous,-1],[next,1]])button.addEventListener("click",()=>{page+=delta;render();});
  show.addEventListener("click",()=>{
    if(active<0)return;
    page=Math.floor(active/BOARD_PAGE_SIZE);render();
    buttons.get(cue.markers[active].semantic_id)?.button.focus({preventScroll:true});
  });
  return {update,highlight};
}
