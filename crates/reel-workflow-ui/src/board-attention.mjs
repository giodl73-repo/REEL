import {boardPage, BOARD_PAGE_SIZE} from "./board-index.mjs";

// Owns only the bounded overview list. The UI resolves current review actions
// by key; the complete queue and its exact asset rules remain outside this DOM.
export function createAttentionList({root,details,pages,onOpen}) {
  const document=root.ownerDocument,summary=details.querySelector("summary"),buttons=new Map();
  const previous=pages.querySelector('[data-action="previous"]'),next=pages.querySelector('[data-action="next"]'),status=pages.querySelector("p");
  const empty=document.createElement("p");empty.className="muted";
  empty.textContent="Choose another review filter to see other items. Media availability and approval authority have not been verified by this overview.";
  let items=[],scope=null,page=0,mounted=false;
  const text=(node,value)=>{if(node.textContent!==value)node.textContent=value;};
  function render() {
    if(!mounted)return;
    const focused=document.activeElement,owned=root.contains(focused)||pages.contains(focused);
    const slice=boardPage(items,page),desired=[],keys=new Set();page=slice.page;
    pages.hidden=slice.pages<=1;previous.disabled=page===0;next.disabled=page===slice.pages-1;
    text(status,`Items ${slice.total?slice.start+1:0}–${slice.start+slice.units.length} of ${slice.total} · Page ${page+1} of ${slice.pages}`);
    for(const item of slice.units){
      keys.add(item.key);let button=buttons.get(item.key);
      if(!button){
        button=document.createElement("button");button.className="attention-item";button.dataset.attention=item.key;
        button.append(document.createElement("strong"),document.createElement("span"));
        const key=item.key;button.addEventListener("click",()=>onOpen(key));buttons.set(key,button);
      }
      text(button.firstElementChild,item.title);text(button.lastElementChild,item.reason);desired.push(button);
    }
    for(const [key,button] of buttons)if(!keys.has(key)){button.remove();buttons.delete(key);}
    if(!items.length)desired.push(empty);
    const keep=new Set(desired);for(const child of [...root.children])if(!keep.has(child))child.remove();
    let cursor=root.firstElementChild;
    for(const button of desired){if(button===cursor){cursor=cursor.nextElementSibling;continue;}if(button.parentNode===root&&root.moveBefore)root.moveBefore(button,cursor);else root.insertBefore(button,cursor);}
    if(owned&&(!focused.isConnected||focused.disabled||focused.closest("[hidden]"))){
      (pages.hidden?summary:status).focus({preventScroll:true});
    }else if(owned&&document.activeElement!==focused)focused.focus({preventScroll:true});
  }
  function update(value,nextScope) {
    const focused=root.contains(document.activeElement)?document.activeElement.dataset.attention:null;
    items=value;
    if(scope!==nextScope)page=0;
    else if(focused){const index=items.findIndex(item=>item.key===focused);if(index>=0)page=Math.floor(index/BOARD_PAGE_SIZE);}
    scope=nextScope;
    if(details.open)mounted=true;
    render();
  }
  function reveal(key) {
    const index=items.findIndex(item=>item.key===key);if(index<0)return false;
    page=Math.floor(index/BOARD_PAGE_SIZE);render();return true;
  }
  for(const [button,delta] of [[previous,-1],[next,1]])button.addEventListener("click",()=>{page+=delta;render();});
  details.addEventListener("toggle",()=>{if(details.open){mounted=true;render();}});
  return {update,reveal};
}
