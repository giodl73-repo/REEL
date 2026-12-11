(() => {
  'use strict';
  const $ = id => document.getElementById(id);
  const svgNS = 'http://www.w3.org/2000/svg';
  let session, candidate, analysis, writtenScore, performanceScore, scoreCandidate, audition, reviewPrompts, sourcePitchPrompts, sourcePitchSummary;
  let selected = null, selectedPerformance = null, pageStart = 0, scorePage = 0, playbackEnd = null;
  const scoreLookup = new Map();
  const audio = $('audio');
  const fmt = value => `${Math.floor(value / 60).toString().padStart(2, '0')}:${(value % 60).toFixed(2).padStart(5, '0')}`;
  const eventById = id => session.events.find(e => e.id === id);
  const edits = event => candidate.edits[event.id] || {};
  const effective = (event, field) => Object.prototype.hasOwnProperty.call(edits(event), field) ? edits(event)[field] : event[field];
  const performanceEdits = note => scoreCandidate?.edits[note.id] || {};
  const effectivePerformance = (note, field) => Object.prototype.hasOwnProperty.call(performanceEdits(note), field) ? performanceEdits(note)[field] : note[field];
  const windowSize = () => Number($('window').value);

  function element(tag, attributes = {}, parent = null, ns = null) {
    const node = ns ? document.createElementNS(ns, tag) : document.createElement(tag);
    for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, String(value));
    if (parent) parent.appendChild(node);
    return node;
  }
  function label(parent, text, tag = 'span') { const node = element(tag, {}, parent); node.textContent = text; return node; }
  function svg(tag, attributes, parent) { return element(tag, attributes, parent, svgNS); }
  function visibleEvents() { return session.events.filter(e => e.end > pageStart && e.start < pageStart + windowSize()); }
  const previewPlaying = () => audio.getAttribute('src') === '/media/preview';
  const clockTime = () => audio.currentTime + (previewPlaying() ? session.passage.start : 0);
  function seek(time) {
    const bounded = Math.max(session.passage.start, Math.min(time, session.passage.end));
    audio.currentTime = bounded - (previewPlaying() ? session.passage.start : 0);
  }
  function play(start, end) { playbackEnd = end; seek(start); audio.play().catch(() => { $('message').textContent = 'Browser could not start audio.'; }); }
  function chooseMode(mode, time, playTo = null) {
    const wasPlaying = !audio.paused;
    $('mode').value = mode;
    const start = () => {
      seek(time);
      if (playTo !== null) playbackEnd = playTo;
      if (playTo !== null || wasPlaying) audio.play().catch(() => { $('message').textContent = 'Browser could not start audio.'; });
    };
    if (audio.getAttribute('src') === `/media/${mode}`) start();
    else { audio.src = `/media/${mode}`; audio.addEventListener('loadedmetadata', start, {once:true}); }
  }

  function showPreview(preview) {
    let choice = [...$('mode').options].find(option => option.value === 'preview');
    if (!choice) choice = element('option', {value:'preview'}, $('mode'));
    choice.textContent = `Candidate take ${preview.preview_id.slice(0, 8)} · unselected`;
    $('preview-status').textContent = `Take ${preview.preview_id} · mix ${preview.mix_sha256.slice(0, 12)}… · unselected`;
  }

  async function renderPreview() {
    const button = $('render-preview');
    button.disabled = true;
    $('preview-status').textContent = 'Rendering saved candidate locally…';
    try {
      const response = await fetch('/api/preview', {method:'POST', headers:{'Content-Type':'application/json'}, body:'{}'});
      const result = await response.json();
      if (!response.ok) throw new Error(result.error || 'Preview failed');
      showPreview(result);
      chooseMode('preview', clockTime());
    } catch (error) {
      $('preview-status').textContent = `Preview unavailable: ${error.message}`;
    } finally { button.disabled = false; }
  }

  function renderReviewPrompts() {
    if (!reviewPrompts?.length) return;
    $('review-card').hidden = false;
    $('review-count').textContent = `${reviewPrompts.length} listening prompts`;
    const list = $('review-list'); list.replaceChildren();
    for (const prompt of reviewPrompts) {
      const button = element('button', {type:'button'}, list);
      const kind = ['short-word-onset-review', 'short-note-slot-review'].includes(prompt.code) ? 'Short note slot' : 'Quiet continuation';
      label(button, `${fmt(prompt.start)} · ${kind} · “${prompt.lyric}”`);
      label(button, `Source ${prompt.source_event_ids.map(id => id.split('-').at(-1)).join(' + ')} · ${(prompt.end - prompt.start).toFixed(3)} s · RMS ${prompt.rms.toFixed(3)}`, 'small');
      button.addEventListener('click', () => {
        const note = performanceScore.notes.find(item => item.id === prompt.note_id);
        if (!note) return;
        pageStart = Math.max(session.passage.start, Math.min(prompt.start - 1, session.passage.end - windowSize()));
        select(prompt.source_event_ids[0]); selectPerformance(note.id);
        const row = [...$('performance-notes').rows].find(item => item.dataset.noteId === note.id);
        row?.scrollIntoView({block:'nearest'});
        chooseMode(audition ? 'audition' : $('mode').value,
          Math.max(session.passage.start, prompt.start - .6),
          Math.min(session.passage.end, prompt.end + .6));
      });
    }
  }

  function renderSourcePitchPrompts() {
    if (!sourcePitchSummary) return;
    $('source-pitch-card').hidden = false;
    $('source-pitch-count').textContent = `${sourcePitchPrompts.length} register prompts`;
    $('source-pitch-summary').textContent = `${sourcePitchSummary.notes} notes screened · ${sourcePitchSummary['unstable-f0']} unstable F0 · ${sourcePitchSummary['short-window']} short windows. Machine estimates from the separated vocal are listening cues; no note is corrected or selected.`;
    const phraseSelect = $('source-pitch-phrase');
    const phrases = new Map(sourcePitchPrompts.map(prompt => [`${prompt.phrase_id}:${prompt.occurrence}`, prompt.phrase_id]));
    for (const [key] of phrases) {
      const option = element('option', {value:key}, phraseSelect);
      option.textContent = key.replace('guajiro-line-', 'Line ').replace(':', ' · take ');
    }
    const draw = () => {
      const list = $('source-pitch-list'); list.replaceChildren();
      const selectedPhrase = phraseSelect.value;
      for (const prompt of sourcePitchPrompts) {
        if (selectedPhrase && `${prompt.phrase_id}:${prompt.occurrence}` !== selectedPhrase) continue;
        const button = element('button', {type:'button'}, list);
        label(button, `${fmt(prompt.start)} · “${prompt.lyric}” · draft ${prompt.score_pitch_midi}, source ≈${prompt.source_pitch_midi_yin.toFixed(1)} MIDI`);
        label(button, `${prompt.phrase_id.replace('guajiro-line-', 'Line ')} · take ${prompt.occurrence} · difference ${prompt.score_minus_source_semitones.toFixed(1)} semitones`, 'small');
        button.addEventListener('click', () => {
          const note = performanceScore.notes.find(item => item.id === prompt.note_id);
          if (!note) return;
          pageStart = Math.max(session.passage.start, Math.min(prompt.start - 1, session.passage.end - windowSize()));
          select(prompt.source_event_ids[0]); selectPerformance(note.id);
          const row = [...$('performance-notes').rows].find(item => item.dataset.noteId === note.id);
          row?.scrollIntoView({block:'nearest'});
          chooseMode($('source-pitch-mode').value,
            Math.max(session.passage.start, prompt.start - .6),
            Math.min(session.passage.end, prompt.end + .6));
        });
      }
    };
    phraseSelect.onchange = draw;
    draw();
  }

  function renderRoleReview() {
    if (!performanceScore) return;
    const groups = new Map();
    for (const event of session.events) {
      if (!event.phrase_id) continue;
      const key = `${event.phrase_id}:${event.occurrence || 1}`;
      if (!groups.has(key)) groups.set(key, {phrase_id:event.phrase_id, occurrence:event.occurrence || 1, events:[]});
      groups.get(key).events.push(event);
    }
    if (!groups.size) return;
    $('role-card').hidden = false;
    const unknown = performanceScore.notes.filter(note => effectivePerformance(note, 'lane') === 'unknown').length;
    $('role-count').textContent = `${unknown}/${performanceScore.notes.length} notes with unknown lane`;
    const list = $('role-list'); list.replaceChildren();
    for (const group of groups.values()) {
      const ids = new Set(group.events.map(event => event.id));
      const notes = performanceScore.notes.filter(note => note.source_event_ids.some(id => ids.has(id)));
      const crosses = notes.some(note => note.source_event_ids.some(id => !ids.has(id)));
      const covered = new Set(notes.flatMap(note => note.source_event_ids));
      const complete = group.events.every(event => covered.has(event.id));
      const lanes = [...new Set(notes.map(note => effectivePerformance(note, 'lane')))];
      const row = element('div', {class:'role-row'}, list);
      const description = element('div', {class:'role-description'}, row);
      const title = group.phrase_id.replace('guajiro-line-', 'Line ');
      label(description, `${title} · take ${group.occurrence} · ${fmt(group.events[0].start)}–${fmt(group.events.at(-1).end)}`);
      label(description, `${notes.length} notes · ${lanes.join(' + ') || 'unmapped'} · ${group.events.map(event => event.spanish).join(' ')}`, 'small');
      const hear = element('button', {type:'button'}, row); hear.textContent = 'Hear source';
      hear.onclick = () => {
        const first = group.events[0];
        pageStart = Math.max(session.passage.start, Math.min(first.start - .6, session.passage.end - windowSize()));
        select(first.id);
        if (notes.length) selectPerformance(notes[0].id);
        chooseMode($('role-mode').value, Math.max(session.passage.start, first.start - .35),
          Math.min(session.passage.end, group.events.at(-1).end + .35));
      };
      const lane = element('select', {'aria-label':`Candidate singer lane for ${title} take ${group.occurrence}`}, row);
      for (const value of ['unknown','male','female','chorus','duet']) {
        const option = element('option', {value}, lane); option.textContent = value[0].toUpperCase() + value.slice(1);
      }
      lane.value = lanes.length === 1 ? lanes[0] : 'unknown';
      const save = element('button', {type:'button'}, row); save.textContent = 'Save lane candidate';
      save.disabled = crosses || !complete || !notes.length;
      if (save.disabled) save.title = 'A linked note crosses this phrase or an event has no note; edit individual notes.';
      save.onclick = async () => {
        save.disabled = true;
        try {
          const response = await fetch('/api/score-phrase-lane', {method:'POST',
            headers:{'Content-Type':'application/json'},
            body:JSON.stringify({phrase_id:group.phrase_id, occurrence:group.occurrence, lane:lane.value})});
          const result = await response.json();
          if (!response.ok) throw new Error(result.error || 'Lane candidate failed');
          scoreCandidate = result;
          $('role-message').textContent = `${title} take ${group.occurrence}: ${lane.value} candidate saved. No role is approved.`;
          if (!$('preview-controls').hidden) $('preview-status').textContent = 'Candidate changed. Render again to hear current edits.';
          renderPerformanceRows(); renderRoleReview();
        } catch (error) {
          $('role-message').textContent = `Could not save lane: ${error.message}`;
          save.disabled = false;
        }
      };
    }
  }

  function renderFacts() {
    $('title').textContent = session.title;
    $('subtitle').textContent = `${session.source_status} · ${session.passage.note || 'Review passage'} · imported score and audio remain immutable`;
    $('facts').replaceChildren();
    const source = session.sources;
    const facts = [`${session.events.length} performed events`, `${fmt(session.passage.start)}–${fmt(session.passage.end)}`, `Original ${source.original.sha256.slice(0, 12)}…`, `Backing ${source.backing.sha256.slice(0, 12)}…`, `${Object.keys(candidate.edits).length} edited events`];
    if (audition) facts.push(`Audition ${audition.output_sha256.slice(0, 12)}… · unselected`);
    for (const fact of facts) label($('facts'), fact, 'span').className = 'fact';
    $('findings').replaceChildren();
    for (const [code,count] of Object.entries(analysis.summary)) label($('findings'), `${count} ${code.replaceAll('_',' ')}`, 'span').className='finding';
  }

  function drawStaff() {
    const root = $('staff');
    root.replaceChildren();
    root.setAttribute('viewBox', '0 0 1200 330');
    svg('rect', {x:0,y:0,width:1200,height:330,fill:'#f3eee3'}, root);
    for (let n = 0; n <= windowSize(); n++) {
      const x = 50 + n * 1100 / windowSize();
      svg('line', {x1:x,y1:62,x2:x,y2:292,stroke:'#d9d0c0','stroke-width':n===0?2:1}, root);
      const tick = svg('text',{x:x+3,y:54,fill:'#675f54','font-size':12},root); tick.textContent = fmt(pageStart+n);
    }
    for (let y = 100; y <= 140; y += 10) svg('line',{x1:40,y1:y,x2:1160,y2:y,stroke:'#736e68','stroke-width':1.2},root);
    const shown = visibleEvents();
    for (const e of shown) {
      const start = effective(e,'start'), end = effective(e,'end');
      const x = 50 + (start-pageStart)*1100/windowSize();
      const w = Math.max(2,(end-start)*1100/windowSize());
      const chosen = Object.prototype.hasOwnProperty.call(edits(e),'pitch');
      const pitch = chosen ? edits(e).pitch : e.pitch_candidate;
      const y = pitch == null ? 171 : Math.max(75, Math.min(186, 140-(pitch-64)*5));
      svg('line',{x1:x,y1:y,x2:x+w,y2:y,stroke:chosen?'#267b71':'#b4864e','stroke-width':2,opacity:.7},root);
      const note = svg('ellipse',{cx:x+4,cy:y,rx:7,ry:5,fill:chosen?'#267b71':'#f3eee3',stroke:pitch==null?'#84898d':'#a26e36','stroke-width':2},root);
      note.setAttribute('data-event-id',e.id);
      note.style.cursor='pointer'; note.addEventListener('click',()=>select(e.id));
      if (pitch == null) {const cross=svg('text',{x:x-1,y:y+4,fill:'#858585','font-size':14},root);cross.textContent='×';}
      const text = svg('text',{x:x,y:215+(shown.indexOf(e)%3)*23,fill:selected===e.id?'#a45f2d':'#3b4145','font-size':12,'font-weight':selected===e.id?700:400},root);
      text.textContent=effective(e,'spanish'); text.style.cursor='pointer';text.addEventListener('click',()=>select(e.id));
      const english = effective(e,'english');
      if (english && english !== '+') {const sub=svg('text',{x:x,y:285,fill:'#727d84','font-size':11},root);sub.textContent=english;}
      if (selected===e.id) svg('circle',{cx:x+4,cy:y,r:11,fill:'none',stroke:'#267b71','stroke-width':1.5},root);
    }
    $('page-label').textContent=`${fmt(pageStart)}–${fmt(Math.min(pageStart+windowSize(),session.passage.end))}`;
    $('prev').disabled=pageStart<=session.passage.start;
    $('next').disabled=pageStart+windowSize()>=session.passage.end;
  }

  function drawWritten() {
    if (!writtenScore) return;
    const root=$('written-staff');root.replaceChildren();root.setAttribute('viewBox','0 0 1200 260');
    svg('rect',{x:0,y:0,width:1200,height:260,fill:'#f3eee3'},root);
    const measures=writtenScore.measures.slice(scorePage,scorePage+4);
    for(const [index,measure] of measures.entries()){
      const left=40+index*285, width=275;
      for(let y=82;y<=122;y+=10)svg('line',{x1:left,y1:y,x2:left+width,y2:y,stroke:'#746f69','stroke-width':1.2},root);
      svg('line',{x1:left,y1:81,x2:left,y2:123,stroke:'#746f69','stroke-width':1.4},root);
      svg('line',{x1:left+width,y1:81,x2:left+width,y2:123,stroke:'#746f69','stroke-width':1.4},root);
      const caption=svg('text',{x:left,y:55,fill:'#635d52','font-size':13,'font-weight':700},root);caption.textContent=`Measure ${measure.number}`;
      if(index===0){const meter=svg('text',{x:left+3,y:72,fill:'#635d52','font-size':11},root);meter.textContent=`${measure.beats||'?'} / ${measure.beat_type||'?'} · ${measure.key_fifths===null?'key not declared':`${measure.key_fifths} fifths`}`;}
      const beatWidth=(width-35)/(measure.beats||3);
      for(const note of measure.notes){
        const x=left+18+note.beat*beatWidth, y=102;
        if(note.rest){const rest=svg('text',{x:x-4,y:y+6,fill:'#5f676c','font-size':21},root);rest.textContent='𝄽';}
        else if(note.unpitched){const mark=svg('text',{x:x-5,y:y+6,fill:selected===note.event_id?'#267b71':'#6a574a','font-size':20,'font-weight':700},root);mark.textContent='×';if(note.event_id){mark.style.cursor='pointer';mark.setAttribute('data-event-id',note.event_id);mark.addEventListener('click',()=>select(note.event_id));}}
        else {const mark=svg('ellipse',{cx:x,cy:y,rx:7,ry:5,fill:'#f3eee3',stroke:'#6a574a','stroke-width':2},root);if(note.event_id){mark.style.cursor='pointer';mark.setAttribute('data-event-id',note.event_id);mark.addEventListener('click',()=>select(note.event_id));}}
        if(note.lyric){const lyric=svg('text',{x:x-4,y:164+(measure.notes.indexOf(note)%2)*24,fill:selected===note.event_id?'#267b71':'#394149','font-size':13},root);lyric.textContent=note.lyric;if(note.event_id){lyric.style.cursor='pointer';lyric.addEventListener('click',()=>select(note.event_id));}}
      }
    }
    $('written-status').textContent=`Measures ${scorePage+1}–${Math.min(scorePage+4,writtenScore.measures.length)} · ${writtenScore.tempo_bpm ?? 'tempo unknown'} BPM candidate`;
    $('score-prev').disabled=scorePage===0;$('score-next').disabled=scorePage+4>=writtenScore.measures.length;
  }

  function renderRows() {
    const body=$('events');body.replaceChildren();
    const shown=visibleEvents();$('count').textContent=`${shown.length} shown`;
    for (const e of shown) {
      const row=element('tr',{},body);
      if (selected===e.id) row.classList.add('selected');
      if (clockTime()>=e.start && clockTime()<e.end) row.classList.add('active');
      for (const value of [fmt(e.start),effective(e,'spanish'),effective(e,'english')||'—',`${effective(e,'pitch') ?? e.pitch_candidate ?? '?'} / ${e.vocal_pitch_candidate ?? '?'}`,effective(e,'lane')]) label(row,String(value),'td');
      row.addEventListener('click',()=>select(e.id));
    }
  }

  function renderPerformanceRows() {
    if (!performanceScore) return;
    const body=$('performance-notes');body.replaceChildren();
    const links=new Map();for(const note of performanceScore.notes)for(const id of note.source_event_ids)links.set(id,(links.get(id)||0)+1);
    const merged=performanceScore.notes.filter(n=>n.source_event_ids.length>1).length;
    const split=[...links.values()].filter(n=>n>1).length;
    $('performance-status').textContent=`${performanceScore.notes.length} notes · ${merged} merged · ${split} split · ${Object.keys(scoreCandidate.edits).length} edits`;
    for(const note of performanceScore.notes){
      const row=element('tr',{},body);row.dataset.noteId=note.id;if(selectedPerformance===note.id)row.classList.add('selected');
      const ids=note.source_event_ids.map(id=>id.split('-').at(-1)).join(' + ')||'unlinked';
      const sourcePitches=[...new Set(note.source_event_ids.map(id=>eventById(id).pitch_candidate??'?'))].join(',');
      const vocalPitches=[...new Set(note.source_event_ids.map(id=>eventById(id).vocal_pitch_candidate??'?'))].join(',');
      for(const value of [`${fmt(effectivePerformance(note,'start'))}–${fmt(effectivePerformance(note,'end'))}`,
        effectivePerformance(note,'lyric'),effectivePerformance(note,'pitch'),`${sourcePitches} / ${vocalPitches}`,effectivePerformance(note,'lane'),ids])label(row,String(value),'td');
      row.addEventListener('click',()=>selectPerformance(note.id));
    }
  }

  function selectPerformance(id) {
    selectedPerformance=id;
    const note=performanceScore.notes.find(item=>item.id===id), change=performanceEdits(note);
    $('performance-empty').hidden=true;$('performance-form').hidden=false;
    $('performance-id').textContent=id.split('-').at(-1);
    const sources=note.source_event_ids.map(eventId=>{const e=eventById(eventId);return `${eventId.split('-').at(-1)} “${e.spanish}” (score ${e.pitch_candidate??'?'}, vocal ${e.vocal_pitch_candidate??'?'})`;}).join(', ');
    $('performance-source').textContent=`Imported ${fmt(note.start)}–${fmt(note.end)} · ${note.pitch} MIDI · source ${sources || 'unlinked'} · ${note.review_state}. ${note.source_event_ids.length>1?'This note absorbs multiple source events.':''}`;
    for(const [field,input] of Object.entries({pitch:'performance-pitch',start:'performance-start',end:'performance-end',lyric:'performance-lyric',lane:'performance-lane',phonetic_hint:'performance-phonetic',review_note:'performance-review-note'}))
      $(input).value=change[field]??note[field]??'';
    $('performance-message').textContent='';renderPerformanceRows();seek(effectivePerformance(note,'start'));
  }

  async function savePerformance(event) {
    event.preventDefault();if(!selectedPerformance)return;
    const note=performanceScore.notes.find(item=>item.id===selectedPerformance);
    const proposed={pitch:Number($('performance-pitch').value),start:Number($('performance-start').value),end:Number($('performance-end').value),
      lyric:$('performance-lyric').value,lane:$('performance-lane').value,
      phonetic_hint:$('performance-phonetic').value,review_note:$('performance-review-note').value};
    const changes={};for(const [field,value] of Object.entries(proposed))changes[field]=value===(note[field]??'')?null:value;
    try{
      const response=await fetch('/api/score-edit',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({note_id:note.id,changes})});
      const result=await response.json();if(!response.ok)throw new Error(result.error);
      scoreCandidate=result;$('performance-message').textContent='Performance-note candidate saved separately.';
      if (!$('preview-controls').hidden && [...$('mode').options].some(option => option.value === 'preview')) $('preview-status').textContent = 'Candidate changed. The loaded take is from an earlier saved version; render again to hear this edit.';
      renderPerformanceRows();renderRoleReview();
    }catch(error){$('performance-message').textContent=`Could not save: ${error.message}`;}
  }

  async function movePerformanceBoundary() {
    if (!selectedPerformance) return;
    const delta=Number($('performance-boundary-ms').value);
    if (!Number.isInteger(delta) || delta===0 || Math.abs(delta)>500) {
      $('performance-message').textContent='Choose a nonzero shift from -500 to 500 ms.';return;
    }
    try {
      const response=await fetch('/api/score-boundary',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({left_note_id:selectedPerformance,delta_ms:delta})});
      const result=await response.json();if(!response.ok)throw new Error(result.error || 'Boundary edit failed');
      scoreCandidate=result.candidate;
      selectPerformance(selectedPerformance);
      $('performance-message').textContent=`Adjacent timing candidate saved: ${fmt(result.boundary.old_boundary)} → ${fmt(result.boundary.new_boundary)}. No score accepted.`;
      if (!$('preview-controls').hidden) $('preview-status').textContent='Candidate changed. Render again to hear this timing.';
    }catch(error){$('performance-message').textContent=`Could not move boundary: ${error.message}`;}
  }

  function select(id) {
    selected=id;
    const e=eventById(id), change=edits(e);
    const measureIndex=scoreLookup.get(id);
    if(measureIndex!==undefined&&!(measureIndex>=scorePage&&measureIndex<scorePage+4))scorePage=measureIndex;
    $('empty').hidden=true;$('form').hidden=false;$('event-id').textContent=id;
    const findings=analysis.findings.filter(f=>f.event_id===id).map(f=>f.detail).join(' ');
    $('source-box').textContent=`Source: ${fmt(e.start)}–${fmt(e.end)} · ${e.phrase_id || 'phrase unknown'} occurrence ${e.occurrence || '?'} · “${e.spanish}” · written-score pitch proposal ${e.pitch_candidate ?? 'unknown'}; isolated-vocal proposal ${e.vocal_pitch_candidate ?? 'unknown'} (${e.pitch_status}) · lane ${e.lane}. ${e.evidence || ''} ${findings}`;
    $('pitch').value=change.pitch ?? '';
    $('start').value=change.start ?? e.start;
    $('end').value=change.end ?? e.end;
    $('lane').value=change.lane ?? e.lane;
    $('spanish').value=change.spanish ?? e.spanish;
    $('english').value=change.english ?? e.english ?? '';
    $('note').value=change.note ?? '';
    $('message').textContent='';
    drawStaff();drawWritten();renderRows();
  }

  async function save(event) {
    event.preventDefault();
    if (!selected) return;
    const e=eventById(selected);
    const proposed={pitch:$('pitch').value===''?null:Number($('pitch').value),start:Number($('start').value),end:Number($('end').value),lane:$('lane').value,spanish:$('spanish').value,english:$('english').value,note:$('note').value};
    const original={pitch:null,start:e.start,end:e.end,lane:e.lane,spanish:e.spanish,english:e.english??'',note:''};
    try {
      for (const [field,value] of Object.entries(proposed)) {
        const old=Object.prototype.hasOwnProperty.call(edits(e),field)?edits(e)[field]:original[field];
        if (old===value) continue;
        const response=await fetch('/api/edit',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({event_id:e.id,field,value:value===original[field]?null:value})});
        const result=await response.json();
        if (!response.ok) throw new Error(result.error);
        candidate=result;
      }
      $('message').textContent='Candidate saved separately from the source.';
      renderFacts();drawStaff();renderRows();
    } catch (error) { $('message').textContent=`Could not save: ${error.message}`; }
  }

  async function boot() {
    const response=await fetch('/api/state',{cache:'no-store'});
    if (!response.ok) throw new Error('Could not load song session');
    const state = await response.json();
    ({session,candidate,analysis,written_score:writtenScore,performance_score:performanceScore,score_candidate:scoreCandidate,audition,review_prompts:reviewPrompts,source_pitch_prompts:sourcePitchPrompts,source_pitch_summary:sourcePitchSummary}=state);pageStart=session.passage.start;
    if (state.preview_configured) {
      $('preview-controls').hidden = false;
      $('render-preview').onclick = renderPreview;
      if (state.preview) showPreview(state.preview);
    }
    if (audition) {
      const choice = element('option', {value:'audition'}, $('mode'));
      choice.textContent = `${audition.language.toUpperCase()} guide · unselected`;
      $('audition-note').hidden = false;
      $('audition-note').textContent = `Pinned ${audition.language.toUpperCase()} guide ${audition.output_sha256.slice(0, 12)}… on this song clock. Saved candidate edits do not change this audio until a new render and assembly is produced.`;
    }
    if(writtenScore){$('written-card').hidden=false;writtenScore.measures.forEach((m,i)=>m.notes.forEach(n=>{if(n.event_id)scoreLookup.set(n.event_id,i);}));scorePage=scoreLookup.get(session.events[0].id)||0;drawWritten();}
    if(performanceScore){$('performance-card').hidden=false;$('performance-title').textContent=`${performanceScore.language==='en'?'English':'Spanish'} performance notes`;renderPerformanceRows();renderReviewPrompts();renderSourcePitchPrompts();renderRoleReview();$('performance-form').onsubmit=savePerformance;$('performance-boundary-save').onclick=movePerformanceBoundary;
      $('performance-hear').onclick=()=>{const n=performanceScore.notes.find(item=>item.id===selectedPerformance);play(effectivePerformance(n,'start'),Math.min(effectivePerformance(n,'end')+.3,session.passage.end));};}
    audio.src='/media/original';$('clock').textContent=fmt(session.passage.start);renderFacts();drawStaff();renderRows();
    audio.addEventListener('loadedmetadata',()=>{if(audio.currentTime===0)seek(session.passage.start);},{once:true});
    const phrases=new Map();
    for(const e of session.events){const key=`${e.phrase_id || 'unmapped'}:${e.occurrence || 1}`;if(!phrases.has(key))phrases.set(key,e.start);}
    for(const [key,start] of phrases){const option=element('option',{value:String(start)},$('phrase'));option.textContent=key.replace('guajiro-line-','Line ').replace(':',' · take ');}
    $('phrase').onchange=()=>{if($('phrase').value){pageStart=Math.max(session.passage.start,Math.min(Number($('phrase').value)-.5,session.passage.end-windowSize()));drawStaff();renderRows();seek(Number($('phrase').value));}};
    $('play').onclick=()=>play(session.passage.start,session.passage.end);
    $('stop').onclick=()=>{audio.pause();playbackEnd=null;};
    $('prev').onclick=()=>{pageStart=Math.max(session.passage.start,pageStart-windowSize());drawStaff();renderRows();};
    $('next').onclick=()=>{pageStart=Math.min(session.passage.end-windowSize(),pageStart+windowSize());drawStaff();renderRows();};
    $('window').onchange=()=>{drawStaff();renderRows();};
    $('score-prev').onclick=()=>{scorePage=Math.max(0,scorePage-4);drawWritten();};
    $('score-next').onclick=()=>{scorePage=Math.min(writtenScore.measures.length-1,scorePage+4);drawWritten();};
    $('hear').onclick=()=>{const e=eventById(selected);play(e.start,Math.min(e.end+.3,session.passage.end));};
    $('form').onsubmit=save;
    $('mode').onchange=()=>chooseMode($('mode').value,clockTime());
    $('seek').oninput=()=>seek(session.passage.start+Number($('seek').value)/1000*(session.passage.end-session.passage.start));
    audio.ontimeupdate=()=>{const t=clockTime();$('clock').textContent=fmt(t);$('seek').value=Math.round(1000*(t-session.passage.start)/(session.passage.end-session.passage.start));if(playbackEnd!==null&&t>=playbackEnd){audio.pause();playbackEnd=null;}if(!audio.paused&&(t>=pageStart+windowSize()||t<pageStart)){pageStart=Math.max(session.passage.start,Math.min(t-.5,session.passage.end-windowSize()));drawStaff();renderRows();}const active=session.events.find(e=>t>=e.start&&t<e.end);for(const note of $('staff').querySelectorAll('[data-event-id]'))note.setAttribute('stroke',active&&note.getAttribute('data-event-id')===active.id?'#d54a3a':'#a26e36');for(const row of $('events').rows){const time=Number(row.cells[0].textContent.split(':')[0])*60+Number(row.cells[0].textContent.split(':')[1]);row.classList.toggle('active',Math.abs(time-t)<.23);}if(performanceScore){for(const row of $('performance-notes').rows){const n=performanceScore.notes[row.sectionRowIndex];row.classList.toggle('active',n&&t>=effectivePerformance(n,'start')&&t<effectivePerformance(n,'end'));}}};
    audio.addEventListener('timeupdate',()=>{if(!writtenScore)return;const active=session.events.find(e=>clockTime()>=e.start&&clockTime()<e.end);if(!active)return;const measureIndex=scoreLookup.get(active.id);if(!audio.paused&&measureIndex!==undefined&&!(measureIndex>=scorePage&&measureIndex<scorePage+4)){scorePage=measureIndex;drawWritten();}for(const mark of $('written-staff').querySelectorAll('[data-event-id]'))mark.setAttribute('fill',mark.getAttribute('data-event-id')===active.id?'#c24838':'#6a574a');});
  }
  boot().catch(error=>{$('title').textContent='Could not open session';$('subtitle').textContent=error.message;});
})();
