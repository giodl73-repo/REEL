# Pulse 03: inspect and edit evidence

## Product outcome

Expose the synthetic fixture's wrong note, short syllable, repeated phrase and
singer handoff as review prompts while keeping source score, event candidate,
performance score and note candidate separate. Let a musician hear a pinned
audition on the same clock without implying the current edits are rendered.

## Current evidence

Rust `shift-boundary` now creates an exact-cache, unselected timing candidate
by moving one shared note boundary within a performed phrase and singer lane.
It preserves the phrase span, imported score, source links, notes, words and
pitches and refuses cross-phrase, cross-lane, noncontiguous and sub-80 ms edits.
The synthetic fixture checks a 110-to-230 ms onset proposal and refusal cases.
An older Leif singer bundle that inventories its nested vocoder is now accepted
only when that complete declared file set matches the installation; newer
separate-vocoder bundles retain the same exact check. The private Guajiro
“chance” A/B in CAIMITOS uses two local synthetic renders on one original
backing clock. Human phrase judgment and natural singer quality remain open.

Rust score-share jobs now permit an owner-selected rhythm-corpus reference as
the score source, while checking its exact selection receipt and reporting its
role. The synthetic test refuses a missing receipt and a research reference.
This supports direct comparison of selected songbook sheets with recording
clocks without relabeling either as a draft.

Rust score/recording share jobs now accept an optional second cache-pinned
recording set. The command recomputes both score comparisons against the same
score and source audio, verifies exact word/event/notation identities and
recording-time occurrence overlap, and labels each prompt's clock sensitivity.
This responds to a private four-song CAIMITOS audit in which seven of 44
original prompts disappeared and five appeared under another candidate vocal
alignment. Join confidence still needs a separate review; prompt survival is
not score approval.

The two-clock report now also carries the alternate evidence's explicit
per-syllable join status and review flag. Surviving prompts are partitioned
into supported candidates, review-required joins, and unassessed joins. This
keeps disputed boundaries visible in the product report while preserving the
source-listening and composer gates.
The report now also names the maximum start/end shift for a word's exact
events and counts supported-join survivors whose boundaries are unchanged
within 2 ms. This prevents a surviving share prompt with moved syllable
boundaries from entering the strict first-listening queue silently.

Rust `compare-score-recording-shares` now verifies a cached notation rhythm
report, exact score/source-audio binding, and full ordered recording event
clock before comparing stressed-syllable shares. A synthetic fixture rejects
changed lyric order and audio binding. Private CAIMITOS pilots compare the
current *Palabras y más palabras* score with its recording and extend the
same method to five uniform-note candidate scores. The 168-word five-song
pass yields 46 threshold listening prompts. No candidate score is selected or
changed by this arithmetic.

Rust `analyze-rhythm-corpus` now accepts an explicit MusicXML `voice_id` when a
single vocal part contains more than one voice. It follows the selected note
stream through backup/forward moves and refuses to hide lyrics on another
voice. A synthetic two-voice regression passes; the private *Palabras y más
palabras* draft now parses voice 1 and exposes whole-word `una` labels without
an event-matched syllabic underlay. This inventories a gap without changing
the score or inferring a correction.

Rust `compare-short-slots` now joins V2 dry-audit notes to exact event IDs in a source-current word-slot corpus, retains full word and syllable position, and computes one reference median per other song. It rechecks the pinned audition chain, source assets and each word slot against its cache-pinned timing ledger, labels a timing-edited target relative to its corpus slot, and withholds rank when too few songs match. A synthetic `donde` fixture proves that `de` joins the second syllable and repeated reference words get one song vote. The private 25-song CAIMITOS corpus and Olas A/B integration are owning-project evidence; the command does not promote their candidate clocks to correct scores.

The *Olas perdidas* timing A/B showed why a lyric-bearing score note cannot be called a word onset: the flagged `de` is the second syllable of `donde`. Rust and the Python prototype now emit `perform.dry-render-audit.v2` with `short-note-slot-review` and `short_note_slots`; the workbench accepts both V1 and V2 reports and displays either short prompt as “Short note slot.” V1 receipts remain historical and pinned. Two real Olas V2 audits retain four and three short note slots respectively. The V2 schema allows a cache-verified dry WAV reference without an optional logical ID, matching Rust's emitted receipt. This changes the evidence label, not the 120 ms threshold or any note clock.

The first private *Olas perdidas* male response audition exposed a nested-bundle verifier conflict: the render requires a `dsvocoder` directory under the singer, but exact singer inventory verification counted those independently registered vocoder files as unexpected singer files. Rust now excludes only that root-level directory from the singer inventory and verifies every file inside it against the separate vocoder bundle. A focused test checks the split and still catches other extra singer files. The corrected Kasori render, exact selected-backing mix and dry audit now pass on 20 Spanish response notes. The dry audit marks four short slots for listening; no performance or score is selected.

Role-labeled OpenUtau profiles now require a matching `vocal_role` in the cached singer model bundle and a cache-pinned provider-source evidence record tied to the same model and singer IDs. `bind-role` refuses mismatched or missing evidence, and `render-openutau` checks the verified role against the engine job. This fixes a real *Olas perdidas* casting error: the provider identifies Kuroki Kasori as male and the nJokis model as Spanish-capable, while the earlier package had labeled it female. The old female job is superseded; a corrected private male job binds the 20 response notes. No audio was rendered. The female lane, audible ensemble structure, score quality, commercial permission and singer selection remain open.

Rust singer binding now checks every selected USTX note's tick position and
duration against the cached effective score and session passage start, using
the same rounding function as score export. This applies to both single-lane
`bind-singer` and multi-lane `bind-role`. The synthetic fixture rejects a
changed score duration and a displaced USTX note even when lyric and pitch
still agree. Real-song compatibility remains a separate integration check;
the guard does not evaluate melody quality or sung phrasing.

The private *Olas perdidas* 28-note Spanish passage exercised `prepare-score`
with 8 female and 20 male-response notes. Its original `bind-role` job used a
miscased Kasori female profile and is superseded by the provider-pinned male
binding described above. That original run found a Rust singer-ID restriction that rejected the
installed ID `Kuroki-Kasori-nJ-0.2.1`; binding and rendering now accept a
versioned ID that starts with an alphanumeric character and contains only
alphanumerics, dots, underscores or hyphens. Path components remain refused.
No vocal render followed: the female P011 pitch evidence has a separate
source-contamination warning. The later role correction found that the
installed Kasori model itself is a Spanish-capable male synthetic singer. The human response role is recorded, while
audible ensemble layering remains open.

Rust `bind-role` now extracts one male or female lane from a cache-verified
multi-lane prepared USTX, requires the profile's explicit matching role, and
writes a single-track OpenUtau job and role-marked receipt. A synthetic
two-lane fixture proves the female note survives extraction with track number
reset to zero and rejects wrong-role, chorus and overwrite attempts. It does
not choose a real singer or supply an ensemble chorus render.

The browser audition path now invokes Rust `render-openutau` and `mix-passage`
after Rust score preparation and singer binding. A retained private Guajiro
English passage rendered an identical dry WAV digest to the previous preview;
the exact-backing mix has the same 1,190,700 stereo frames at 44.1 kHz and
decoded samples within one PCM24 step. The browser server remains Python,
and this technical parity is not a listening or score selection.

The browser candidate preview now calls Rust `bind-singer` after score
preparation and retains its receipt in the versioned plan. The synthetic
fixture checks that a saved pitch edit reaches the bound USTX and that the
browser reuses a completed audition.

Rust `bind-singer` now consumes a cached `prepare-score` receipt and a scoped
local synthetic profile, then writes a singer-specific USTX and engine job with
cache locators. It refuses a language mismatch, human-voice profile and multiple
score lanes. The retained Guajiro English Leif profile produced all 61 notes
unchanged from the earlier Python preview, with the same singer and phonemizer.
This was the earlier job preparation checkpoint; audible take selection is open.

Rust `compare-word-clock-methods` now recomputes two cached word-clock jobs
for the same target word and requires unchanged selected recordings and exact
reference occurrence identities plus overlapping recording-time word spans.
The latter gate was added after the private *El rey de los gitanos* `una` case
put the same event IDs about four seconds apart in two alignment streams; that
case is an occurrence-location conflict, not a syllable-boundary comparison.
It reports sign and threshold stability only for compatible spans, so
a boundary-method reversal does not enter a score-repair queue as if the
stressed-slot difference were robust. A synthetic reversal passes; changed
source audio or reference word identity fails. The private *El lamento del
monte* `para` case motivated this product gate; its two clock methods remain
machine candidates, not composer decisions.

The cross-song Rust word-clock report now retains each target's event IDs and
every matched reference occurrence's word ID, event IDs and stressed-slot share.
The one-median-per-song arithmetic remains unchanged. This exposes the exact
phrases behind CAIMITOS comparison prompts for source and disputed-join review;
it does not accept a candidate clock as an independent score measurement.

Rust `calibrate-word-clocks` now compares a validated score word set with a
cache-bound recording word/phone ledger on the same source audio. It preserves
repeat order, excludes unresolved phone labels from numeric prompts and marks
long terminal consonant assignments for boundary review. Synthetic repeat,
source mismatch and cached-job tests pass. The private Pregón adapter reproduces
all 47 prior word matches, four exclusions and six prompts; one trailing MFA
word label over blank-phone silence is separately discarded. No score edit or
musical selection follows this arithmetic check.

The proposed Guajiro second calibration would have been circular: all 48
candidate score-word durations equal their source MFA recording words. The
calibration job now requires a comparison-basis declaration. Rust accepts
independent prompts only for verified selected notation and suppresses prompts
for shared recording-derived clocks. This protects the review queue from a
false validation claim.

The editor's saved-candidate preview now invokes Rust `prepare-score` and
retains its cache-verified receipt in the versioned plan. The Rust executable
hash contributes to preview identity. Synthetic preview tests pass with a
saved pitch edit; a private Guajiro English prepare-only plan matched the
previous 61-note effective score and parsed USTX. No new vocal render or
listening judgment followed this integration check.

The Rust `prepare-score` command now verifies cached song-session, imported
score, candidate and source assets; applies saved edits without changing the
import; exports singer-free USTX; and caches the outputs with a technical-only
receipt. The synthetic fixture covers a lengthened syllable and two singer
lanes, plus stale hash, phonetic-hint, overlap and overwrite refusals. On the
private Guajiro passage, both Spanish and English effective scores and parsed
USTX matched the existing Python preview outputs exactly; the English case
included its saved pitch edit. This moves score preparation into the Rust
runtime while singer selection and audible quality remain open.

The synthetic two-lane fixture still emits separate prompts for all four
seeded cases. Candidate edit/export tests preserve imported source bytes. The
workbench now accepts a hash-verified whole-song assembly receipt as a fourth
playback mode. A synthetic HTTP test confirms ranged WAV playback and rejects
a cached wrong-backing receipt. The private Guajiro session loads 188 source
events, 56 written measures, 187 English performance notes, and a pinned
150-second unselected English guide on one clock. The owning project keeps all
private song and model bytes.
The score-bound dry-render audit now measures each sung note and links quiet
interval prompts back to source event IDs. A synthetic signal fixture verifies
the prompt and a changed-dry rejection. The private Guajiro guide produces
two quiet-continuation prompts and four short-word-onset prompts; they are
listening cues rather than automatic corrections.
The editor can now load multiple cached passage audits, verify their source
note links against the full performance score, and play each prompt on the
pinned audition clock. The private Guajiro page exposes all six prompts.

The candidate-preview CLI snapshots a saved performance-note candidate,
synthetic singer profile and source hashes into a versioned score/USTX/engine
plan, then renders and mixes an unselected take. A synthetic test proves a
pitch edit gets a distinct preview ID while imported bytes stay fixed, and
rejects unsupported phonetic hints and human-voice profiles. The private
Guajiro pilot sounded a bounded 57-to-55 MIDI “ma” proposal in English using
the same Leif Soil singer and exact backing; composer selection remains open.
The local editor now accepts a configured private preview profile and renders
the saved note candidate from its own button. It verifies a completed preview's
engine/dry/mix chain before reuse, serves the resulting mix with byte ranges,
and maps passage-local preview audio to the recording clock. A synthetic HTTP
test covers the endpoint, playback, exact reuse, cross-origin refusal, and
substituted cached output refusal. The Guajiro 62-event/61-note passage
reopened its existing pitch-55 take from the editor with the exact mix hash.
The same editor/render route also produced and reopened a complete 150-second
Guajiro English preview from the unchanged 187-note candidate, alongside the
pinned guide and six dry-vocal prompts. The owning project's 34-asset manifest
hydrates; full-song musical and lyric judgments remain open.
The first Guajiro passage now also has a 62-note Spanish candidate rendered
through the same local preview route with a registered Kasori technical singer.
The private project compares Spanish Golden, Spanish guide and English guide
on the same 27-second clock. A source-linked dry audit found one low-energy
Spanish syllable and eight short onset prompts; none selects a correction.
This proves a bilingual first-song technical path, while role routing and
hands-on musical judgment remain open.
The owning project then screened the Spanish isolated vocal against nine notes
in one phrase. Source F0 estimates were MIDI 52–59 while the unapproved draft
used 67–83. A separate nine-note pitch candidate rendered through PERFORM
without changing timing, words, source links, singer or backing. Its focused
dry-vocal pitch moved to about MIDI 57 and its only isolated-low-energy prompt
disappeared. The candidate and original high draft remain separate, unselected
auditions for composer listening.

The generic `audit-source-pitch` command now screens all linked score notes
against a cache-verified isolated vocal, preserving the source and draft hashes.
Its synthetic known-tone fixture flags an octave difference, accepts a match,
skips silence, and rejects a changed cached vocal. On Guajiro's 188-note
Spanish draft it produced 126 stable register prompts, nine screened notes,
32 unstable F0 windows and 21 short windows. Of 120 flagged notes with an
earlier event pitch proposal, 109 estimates are within two semitones. Both
screens use the same isolated vocal, so that agreement is not independent
confirmation. No score correction was selected.
The editor now opens the cached source-pitch report only when its session,
score, vocal and all note links match the current song. Its separate queue
filters by phrase and plays each flagged note in original or isolated-vocal
context. The private full-song Spanish page returned 188 events, 188 notes and
126 prompts; its page, script and source-vocal byte range returned 200, 200
and 206. Composer review and correction remain open.

Phrase-level role review now groups source-linked score notes for original or
isolated-vocal listening. A listener can save one candidate lane per phrase;
the route validates complete coverage, refuses cross-phrase note links,
retains unrelated edits and leaves the imported score untouched. Synthetic
HTTP tests cover the route, cross-origin refusal and invalid roles. Guajiro's
188 Spanish notes remain unknown across 24 score edit groups. The human form
has 23 occurrences with no chorus flags but blank voice IDs; those records
cannot establish a male lead or any selected singer lane.

## Open review

Rust `analyze-rhythm-corpus` now accepts a cache-verified, owner-declared
selected-score reference set and one draft target. A synthetic fixture checks
6/8 dotted-quarter normalization, multi-note spans, changed-score refusal,
and reference selection gating. The private Cantaré/Pregón/Guajiro score-only
run reproduces 130/155/188 lyric event counts and 54/34 MusicXML
continuations; its report remains in CAIMITOS. Two selected references are
insufficient for held-out evaluation. No word-stress rule, timing edit, or
musical approval follows from the comparison.

The Rust `track-pyin`, `track-crepe`, and `compare-phrase` commands now produce
cache-bound frame pitch and phrase evidence without changing a score. In the
private Guajiro 21.50–29.65 s proof, 16 of 19 notes give concordant register
prompts, one conflicts between methods, and two are too short for stable
comparison. Two score gaps remain unresolved. The human form's candidate
phrase endings differ from the draft notes by +0.260 and -0.701 s and both
ending intervals have isolated-vocal energy. A private original/A/B page lets
the composer hear the exact passage; no corrected note, clock or take is
selected. Both trackers share one separated stem, so acoustic independence is
limited. The owning project's 22-asset manifest hydrates.
The next Guajiro window exposed a partial phrase-tail risk: the first 35.0 s
comparison omitted the human-form candidate's 36.002 s line-four ending while
counting the available tail frames. `compare-phrase` now rejects an out-of-window
form ending, with a regression test. The rerun through 36.005 s gives 14
concordant pitch prompts in 16 notes, one method conflict, one short note, and
a fully measured 1.162 s phrase-ending discrepancy. The owning project kept
timing unresolved and rendered an unselected 30-edit passage for listening.

Rust `review-notes` now validates the cached session, Spanish draft, isolated
vocal and source-pitch audit before writing a separate phrase review queue. The
private Guajiro run preserves all 188 note/event links in 24 groups, including
four notes with an explicitly unmapped line ID. Four score-spaced gaps carry
10 ms isolated-vocal RMS measurements and remain causally unresolved. Written,
acoustic, octave and unknown alternatives are available only where the YIN
screen is stable. Seven Rust tests, the 30 Python prototype tests, ROLES,
PITFALL, VTRACE, Node syntax and the owning project's six-asset hydration
manifest passed. This does not complete pYIN, original-mix gap comparison,
local AI pitch inference, or composer selection.

Giovanni specified Rust as the PERFORM runtime. The first Rust
`render-openutau` command validates a retained private Guajiro job and
registered local synthetic model bundle, invokes the pinned OpenUtau host,
and reproduces the earlier dry WAV byte for byte (SHA-256
`8438ca8da3c7f940e6a0f82630902caeb4575837f6c6db2a46ec699a74a1c8bd`,
1,164,472 frames). Preview planning, mixing, editor, and phonetic controls
remain Python prototype code, so this is a migration checkpoint, not an all
Rust end-to-end song proof.

The fixture has not had an independent hands-on musician walkthrough. No
candidate note has been accepted as a correction. The private Guajiro lyric,
pitch, singer and full-song listening decisions remain with its principals.
Pulse 03 stays active until those workflow findings are recorded.

Rust whole-song assembly now has a V2 parallel-role contract for separately scored male, female and chorus passages. Different roles may overlap; one role cannot overlap itself. A synthetic two-role job runs through both Rust passage mixes and V2 assembly, confirms dry-stem summation on the shared backing clock, and rejects role, receipt and backing mismatches before output. A private real-engine duet, V2 browser playback and human singer-role review remain open. Existing V1 sequential jobs retain their receipt format.

Rust `compare-word-clocks` now accepts a `selected-notation-clock` bound to an owner-selected rhythm report, score and receipt. It checks lyric-event identity, order, text and score-tempo duration before comparison. A synthetic regression rejects changed duration and event location. The owning CAIMITOS project uses this to prepare candidate Cantaré and Pregón cubano word clocks and a 32-song review table. The new clocks represent notation spans, not measured recording phrasing; no composer score change follows from a word-clock prompt.

The first real external Spanish score pilot uses OpenScore Lieder CC0 source bytes pinned in CAIMITOS. Rust `analyze-rhythm-corpus` now permits a balanced MusicXML backup/forward pair for direction placement while still rejecting displaced notes. The valid Spanish score has 62 lyric events and a 55-quarter-beat tempo, well below Cantaré's selected pulse; a second catalogue link resolves to a different German song and is excluded. This tests source vetting and the research-reference boundary, not a same-tempo word-length baseline.

Rust `compare-word-clocks` now supports CC0 research notation without invented BPM: it verifies a cached source record and rights snapshot, exact lyric-event order and quarter-beat spans, then compares within-word stressed shares while labeling the method difference. A synthetic regression rejects a changed license. CAIMITOS has a first private *La Cucaracha* score pilot with 12 conservative two- or three-syllable word candidates and no linked recording; any cross-song prompts remain listening questions.

The next external score revealed a multi-verse input boundary. Rust `analyze-rhythm-corpus` now supports 2/4 quarter pulses and requires an exact verse number where MusicXML lyrics overlap. It rejects duplicate selected-verse syllables on a note and preserves gaps in that layer; `compare-word-clocks` checks the same verse binding. Synthetic tests pass, and the pinned CC0 *La Paloma* verse-one pilot inventories 182 lyric notes. Its verse two has two ambiguous duplicate-label notes and is excluded pending source review.

Rust `summarize-score-share-campaign` now checks a selected-source inventory against each cache-bound song report and its originating job. Its synthetic fixture rejects substituted source audio and duplicate song IDs. It emits numerical listening leads and per-song-balanced common-word medians; unresolved performed-form conflicts remain explicit review entries. Private song data and human listening decisions remain in CAIMITOS.

Rust `crosscheck-reference-campaign` now verifies the 31 numerical campaign songs against their exact external word-clock jobs and reports before joining word IDs, spelling, syllable count and stress. A synthetic fixture rejects substituted target audio. The private CAIMITOS run found 240 external-reference words: 184 target shares match the current score report within 0.002, and 56 differ despite the same selected audio. Eleven matching-share words prompt listening under both comparisons; only two include public notation references. This is clock and reference triage, not a score correction or independent singing-quality result.

Rust `audit-score-transport` now keeps an owner-selected pulse separate from source MusicXML without a numeric tempo. It checks score/audio bindings, exact decision excerpts, meter, and any engraved tempo before converting syllable beats to seconds. A synthetic fixture rejects a substituted score and missing decision excerpt. The owning project's first transport audit is Guajiro, whose song-specific 86.05-QPM / 3/4 decision supersedes a historical inherited 92-QPM package for this purpose. This adds an absolute note-length screen without accepting note edits or singer quality.

The optional source-matched recording comparison checks ordered syllable identity and duration, tolerating performance ledgers that omit a redundant source-audio field while requiring their clock set to bind the exact source. It preserves event review flags and counts large differences both overall and among unflagged events. The owning project used it for a 32-song transport inventory: 27 current score candidates support a bounded selected-transport audit; five have specific catalog, score/header, redesign, or performed-form holds. This does not select revised score rhythm or certify singer naturalness.

The private 32-song audit exposed a clock-provenance trap: Olas perdidas has 47 unflagged duration differences, but its timing evidence is a performance-score ledger. Rust transport reports now carry the verified timing ledger schema, status, and hash so callers can classify its basis before calling a difference acoustic. The corrected project listening queue excludes Olas and binds source-audio, vocal, and global-alignment evidence for its seven acoustic candidate examples. No score edit follows from an event flag alone.

The score-share campaign now accepts V2 jobs with a cache-pinned human form disposition on a numerical song. Rust checks that its selected recording, line number and confirmed occurrence count match the entry and reports the receipt with the song. A synthetic test rejects a substituted source or repeat count. This lets an owning project explicitly lift a prior form hold after listening while retaining its candidate score and timing limitations.
