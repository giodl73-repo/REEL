// Serialize reads. Polls join the current read; manual refreshes request at most
// one trailing read so a click during an older request still observes new data.
export function createRefreshQueue(observe) {
  let running=null,trailing=false;
  return (force=false)=>{
    if(running){trailing ||= force;return running;}
    running=Promise.resolve().then(async()=>{
      try{
        let requested=force||trailing;
        do{trailing=false;await observe(requested);requested=trailing;}while(requested);
      }finally{running=null;trailing=false;}
    });
    return running;
  };
}

// Revisions order observations within one pinned workspace. A basis identifies
// content; a revision by itself does not invalidate derived views.
export function observationChange(current,incoming) {
  if(current&&current.board_pin!==incoming.board_pin)throw new Error("Source changed. Reopen the pinned workspace.");
  if(current&&incoming.revision<current.revision)return "stale";
  return !current||current.basis_sha256!==incoming.basis_sha256?"changed":"unchanged";
}
