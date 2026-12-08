# Milestones V0

## M0 — Product foundation

- Establish repo, product boundary, data policy, and first synthetic fixture.
- Define versioned song-session, review-event, engine-job, and render-receipt
  schemas. Verify hashes, clock transforms, and input availability locally.

## M1 — Score truth

- Import MusicXML plus a recording/stem pair and expose the performance form.
- Show score notes/rests and performed words/phones on one clock.
- Record repeat, note, timing, and role defects as stable review events.
- Export a corrected candidate without changing imported score or audio.

## M2 — Singing engine host

- Run at least one local score-conditioned backend behind a common job API.
- Render dry Spanish and English phrases, retain model/voice/phoneme settings,
  and measure pitch, gaps, pronunciation, and source-melody fit.
- Add a second independent route before treating one model's defects as score
  defects. If neither passes listening, develop or adapt a local model using
  appropriately licensed/consented data.

## M3 — First end-to-end studio slice

- Edit, validate, render, mix, and A/B one bounded solo phrase in the UI.
- The project pilot is Guajiro; the repository fixture is synthetic.
- The result must expose a wrong note, a crushed syllable, a repeat, and a
  singer-lane change without hiding ambiguity behind a pass score.

## M4 — Role and language stress tests

- Test lead/response, duet, chorus, and English stress/phoneme edits.
- The project pilots are Pregón cubano and a selected duet excerpt.
- Establish song-independent quality gates for all 32 CAIMITOS packages.

## M5 — Production rollout

- Package accepted Spanish and English performance-score inputs, dry vocal
  stems, exact-backing mixes, comparison pages, and receipts per song.
- Keep all private data and human creative selections in CAIMITOS. REEL
  consumes only exact selected audio deliveries for films.
