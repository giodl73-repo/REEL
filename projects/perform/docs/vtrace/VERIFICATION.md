# Foundation verification plan

## Adjacent phrase boundary candidate — 2026-09-29

Rust `shift-boundary` applies an exact-cache score candidate, verifies adjacent
notes belong to one performed phrase and singer lane, and moves their shared
boundary without changing the phrase span. Its synthetic fixture lengthens a
110 ms onset by 120 ms, checks the next note starts at the new boundary, and
rejects a sub-80 ms note, a cross-phrase shift and a wrong score digest. This
is a reproducible timing proposal, not a pronunciation or score verdict. The
owning project's Guajiro audition and human listening remain separate.

## Selected reference score/recording shares — 2026-09-29

The score-share command now accepts an owner-selected rhythm-corpus reference
as its score source, verifies its cached selection receipt, and carries its
role into the report. The synthetic regression accepts that exact reference
and rejects a missing receipt or research reference. This enables selected
songbook sheets to be compared with separately pinned recording clocks without
duplicating them as draft targets. Source listening and review remain required.

## Score/recording stressed-share comparison — 2026-09-29

Rust `compare-score-recording-shares` verifies a cached score rhythm report,
score/source-audio binding, recording word set, and every lyric-event position
before calculating within-word stressed shares. The synthetic test compares
equal score beats with unequal recording seconds and rejects changed lyric
order or bound audio. The private CAIMITOS five-song pass compares 168 words
and produces 46 listening prompts. Numeric differences are not score defects;
source listening, word identity review and held-out evaluation remain open.

## MusicXML voice selection — 2026-09-29

The rhythm corpus job may pin `voice_id` inside an exact cached MusicXML part.
Rust follows the selected voice through backup/forward cursor movement,
rejects overlap, missing voices, and lyric-bearing skipped voices, and names
the chosen voice in the report. The synthetic two-voice fixture covers these
cases. The private *Palabras y más palabras* score parses with voice 1 and
retains only 31 whole-word lyric events for 118 performed syllable events;
this establishes an underlay coverage gap, not musical approval.

## Score to recording calibration — 2026-09-28

Rust `calibrate-word-clocks` verifies a cached score set, a same-audio
recording word/phone ledger, and the job; it retains repeated occurrence
order and excludes unresolved `spn` phones from duration prompts. Synthetic
tests cover repeats, changed audio and a changed uncached job. A private
Pregón pilot matched the prior 47 score word rows, four unresolved-phone
exclusions, 43 eligible durations and six prompts. The pilot also exposed a
trailing MFA word label over blank-phone silence, which the project adapter
records and excludes. These are technical checks, not listening or score
approval.

The attempted Guajiro second case showed that all 48 candidate score-word
durations exactly equal the MFA recording words from which they were derived.
That is a shared clock rather than independent evidence. Calibration jobs now
declare `independent-notation` or `shared-recording-derived`; Rust refuses an
independence claim for a candidate-score clock and suppresses correction
prompts for shared clocks. Synthetic tests cover both paths.

## Rust score preparation — 2026-09-28

`prepare-score` now verifies cached session, imported score, candidate, and
session sources before applying score edits and exporting singer-free USTX. A
synthetic two-lane fixture checks a lengthened syllable, exact source binding,
phonetic-hint refusal, lane overlap refusal, and output overwrite refusal.
The private Guajiro pilot produced effective-score JSON and parsed USTX equal
to the existing Python previews for both the 62-note Spanish passage and the
61-note English passage with its saved pitch edit. That establishes interchange
parity for those inputs; engine render, audible phrasing and composer selection
remain separate evidence.

The local saved-candidate preview now calls the Rust preparer and records its
cache-verified receipt in the plan. A synthetic editor-preview test checks the
receipt and reruns after a saved pitch edit. The private Guajiro English
prepare-only run produced a 61-note, one-edit plan with effective-score JSON and
parsed singer-free USTX equal to its earlier Python preview. No new audio was
rendered for this integration check.

## Word identity and omission verification — 2026-09-28

The word-clock set contract now allows explicit `reviewed`, `candidate`, or `unspecified` wording status and a list of excluded timing events. Rust rejects excluded IDs that are absent, duplicated or used by a compared word; the existing exact duration checks remain. Private CAIMITOS proofs accepted a 110-of-120-event *¿Por qué vuelan?* reviewed-form subset with ten excluded candidate repeat events, and an 85-event *De colores* candidate exact-text join. This verifies bounded input handling, not sung form or wording approval.

## Word clock comparison evidence — 2026-09-28

Rust `compare-word-clocks` verifies exact cached audio, word-set and timing-event bytes, checks every retained syllable duration against its source event, and compares one median per reference song. The synthetic fixture covers a mixed-method prompt, duplicate-song rejection and altered-duration rejection. A private CAIMITOS pilot used 27 source-bound reference songs against Si… and produced 18 comparisons and three threshold prompts. The pilot proves tool execution and evidence lineage; word/stress adjudication, human listening and held-out defect evaluation remain open.

## Current document gate

Run commands in `CONTEXT.md`. Synthetic tests exercise the session, candidate,
analysis, HTTP, imported-vocal mix, and USTX split/merge boundaries. The CAIMITOS pilot
separately checks ten cache objects.

## Product proof still required

| Requirement | Planned proof | Current result |
|---|---|---|
| REQ-001 | Import/edit fixture proves source hash and ID do not change | partial: synthetic immutable-edit and hash tests pass |
| REQ-002 | Deliberately wrong note, short syllable, repeat, and role switch are all found without invented certainty | partial: synthetic five-event fixture proves all four review prompts, including sounded A4 versus written F♯4; musician UI inspection and real-song adjudication pending |
| REQ-003 | Uncovered real-voice job fails before inference; covered synthetic job succeeds | partial: mix import rejects missing/wrong-scope human permission; OpenUtau adapter permits registered synthetic singer only; human synthesis gate pending |
| REQ-004 | Exact input/output hashes round-trip; changed backing produces distinct receipt | partial: synthetic score/render/dry substitution tests and private 61-note Guajiro English score-bound mix; output hash matches earlier exact-backing mix; human review pending |
| REQ-005 | Musician edits both languages and auditions dry/mixed takes | partial: source playback, candidate edits, and local Spanish dry technical guide; bilingual Guajiro listening pending |

Two synthetic USTX tests prove merge/split identity and reject a modified
source or incomplete coverage. The Guajiro import maps all 62 source events
through 61 English performance notes; the singer-free export loads in the
installed OpenUtau 0.1.569 beta parser. This verifies interchange structure,
not melody, lyric fit, voice quality, or singer-engine output.
An additional candidate test proves a note pitch can change and export while
the imported USTX, performance score, and source-event links remain byte-for-byte
intact. The browser loaded the 61-note Guajiro score and showed both note and
source relationships; no human edit or listening selection is recorded.

The first local OpenUtau adapter verifies 67 singer and 5 vocoder files, a
cache-registered six-note Spanish USTX, and a pinned core DLL. It rendered a
nonempty 186533-frame WAV twice with the same output hash. The prior direct
probe's 46-byte empty WAV is recorded as PERF-PF-05. The private CAIMITOS
11-asset manifest verifies retained job, receipts, bundles, and audio. This
does not test English phonemes, Guajiro score correctness, or voice quality.

The first Guajiro use of that adapter also produced two 10-note Spanish pitch
guides and exact-backing mixes with a private three-way page. This tests a
bounded score-to-engine-to-mix path on the first song, while preserving the
two-semitone “ma” conflict and the unmeasured 30 ms note for composer review.
It is not an English vocal or an approved correction.

A separate creator-published native-English male model, Leif DS v111, passed
private archive/model hydration (66 singer files and two integrated vocoder
files). The Guajiro passage now has a 61-note direct English dry render and a
27-second mix over the exact original backing, plus two nine-note pitch
variants. The named lower “Soil” mode changed the audio compared with the
same-note default-color control. Repeating one Leif job changed WAV bytes by
at most one PCM16 step; the two 178956-frame WAVs correlated above 0.99999999.
These are technical checks. English phrasing, lyrics and voice fit remain open
for hearing review. The model's embedded terms require a separate commercial
license, which has not been recorded.

PERFORM's mix command also reads the cached 61-note performance score, checks
every pitch, lyric, and note time against the engine USTX, verifies the Leif
Soil job/receipt/dry WAV chain, and mixes over the pinned original backing.
Its PCM24 output hash is `8f3d1de748d8cb576da02c295f53d35b37f822fe1d89e1e63ebb98240f612b98`,
byte-identical to the earlier project-side review mix. A synthetic fixture
rejects substituted dry audio and a changed USTX pitch. This verifies the
chain and mix arithmetic for this passage, not its unreviewed score.

The product-owned four-second synthetic fixture generates sine-wave source
audio and MusicXML. It has a 70 ms syllable, two occurrences of one phrase, a
male-to-female handoff, and a final sounded A4 against a written F♯4
candidate. The analyzer emits six review findings, including one for each
seeded case. The workbench loaded all five events and two measures from
cache-verified sources. This tests defect visibility, not singing quality.

L0 is local schema/fixture validation once present. L1 adds all repo checks and
editor/audio smoke before push. L2 adds a project-owned pilot, listening review,
consent review, and exact-asset hydration before any real-song claim.

The whole-song assembler now has a synthetic two-passage fixture. It proves
full-clock output, exact two-event coverage, and refusal of a missing event or
substituted mix receipt before any output is written. The private Guajiro
assembly linked all 188 performed events through three provisional English
passages and the original 150-second backing. Four historical first-passage
phrase labels differ from the later full-song occurrence ledger; the receipt
names those IDs. This is engineering coverage evidence, not a listener verdict
or approval of its score, lyric, singer or final mix.

The workbench can now open an already cached whole-song assembly receipt as a
fourth playback mode. A synthetic fixture checks byte-range playback and
rejects a cached receipt that names the wrong backing; the private Guajiro
workbench loads the 188-event English guide beside its 187-note score. The
audition remains pinned to its render receipt when a score candidate changes.
This closes a playback wiring gap, not the human listening requirement in
REQ-005.

The dry-render audit verifies a score-bound job chain before measuring PCM
energy for each linked performance note. Its synthetic fixture has an actual
silent middle note between louder neighbors; the audit flags that note and
rejects a changed dry-vocal asset before writing a report. The private Guajiro
audits cover 61, 64 and 62 notes. They prompt review of two quiet continuations
and four short note slots (historical V1 reports called them word onsets). The 60 ms “to” itself has substantial signal;
only its following continuation is quiet. This is signal evidence, not a
phonetic explanation or performance-quality verdict.

The workbench's optional dry-audit queue verifies each report in the cache,
checks its passage score, dry vocal, model and render assets, then binds every
reported note to the open full-song performance score and the exact dry vocal
in the pinned audition. The synthetic test rejects a duplicate, changed
report or different audition vocal. The private Guajiro workbench exposes
the six flagged notes as context playback buttons. Listening and edits are
still human review tasks.

The candidate preview command records exact imported score, edit ledger,
model profile, terms and implementation hashes before producing a new
effective score and USTX. A synthetic test changes one pitch and gets a new
preview ID without changing source bytes; unsupported phonetic hints and a
human-model profile fail before rendering. The private Guajiro first-passage
test changes only the English note linked to source `EGP-PERF-V1-006` from
MIDI 57 to 55. Its scored OpenUtau render and exact-backing mix have separate
cache receipts. This demonstrates the edit-to-render path, not an approved
melody or natural performance.

The private first song now also ran the same preview contract on its whole
150-second English score: 188 immutable source events, 187 working performance
notes, and an empty saved note candidate. Its continuous Leif Soil preview has
6,615,000 stereo frames at 44.1 kHz and was reopened in the local editor
beside the pinned guide and six dry-vocal prompts. The new mix and the earlier
continuous take differ by RMS 0.000005181; this checks clock and render
continuity, not lyric, melody, singer quality or release readiness. The owning
project's 34-asset manifest verifies the exact private render chain.

The private Guajiro first passage now has a separate 62-note Spanish score
with complete links to the same 62 source events. A registered Spanish
synthetic singer produced a dry vocal and exact-backing mix; the local editor
reopened its versioned receipt. Its 62-note dry audit found a low-energy “ga”
slot at 25.88–26.01 seconds: generated RMS 0.012846842 versus isolated source
vocal RMS 0.138311803. Eight short onsets are also listening prompts. The
three-way private player offers Spanish Golden, Spanish technical guide and
English technical guide on one clock. The owning project's 38-asset manifest
hydrates. These results verify bilingual routing and an audible discrepancy,
not score accuracy, naturalness, singer suitability or publication rights.

A follow-up controlled score candidate changed nine pitches in one Spanish
Guajiro phrase after a bounded isolated-vocal YIN screen showed a possible
register conflict (source MIDI 52–59; draft 67–83). It preserved clocks,
lyrics, source links, singer and exact backing. The focus note's dry RMS rose
from 0.012846841 to 0.074338704 and the single low-energy prompt disappeared;
eight short-onset prompts remained. PCM mix difference RMS is 0.060670533 in
the changed phrase versus 0.000734670 before and 0.000262970 after. A private
38-asset manifest hydrates both takes and their evidence. The F0 screen lacks
voicing confidence and cannot certify the source melody or justify promotion
without composer listening.

The generic `audit-source-pitch` command verifies session assets and the
performance-score hash in cache before scanning note windows. A synthetic
220 Hz fixture confirms a 12-semitone disagreement prompt, matching note,
silent note and changed-vocal rejection. Its private Guajiro run covers 188
Spanish draft notes: 126 stable register prompts, nine screened, 32 unstable
F0 and 21 short. Prior event estimates are within two semitones on 109 of 120
comparable flags, but are drawn from the same vocal stem. The owning project
keeps the report and four-asset hydration manifest; no score was corrected.
The workbench loader also rejects changed cached report bytes, mismatched
session/score/vocal hashes, incomplete note coverage and changed note links.
Its synthetic test opens the source pitch queue from an exact cached report
and rejects a changed source-event link. The private Spanish editor at
`http://127.0.0.1:8780/` returned 188 source events, 188 score notes and
126 prompts from the exact report; its page and script returned HTTP 200,
and ranged source-vocal playback returned HTTP 206.
The phrase-lane route edits all linked performance notes in one candidate
transaction and rejects invalid lanes and notes crossing a phrase boundary.
A synthetic HTTP fixture assigns two notes to one candidate male lane while
preserving the imported score, rejects a foreign origin, then rejects a
cross-phrase link without changing the saved candidate. The private Spanish
page shows 188 unknown lanes across 24 score edit groups; no role was assigned.

Rust `audit-dry` adds a cache-verified render inspection path. Eighteen Rust
unit tests pass, including a seeded quiet interior slot, a short word onset,
and a foreign source-event link. Against three private Guajiro English jobs,
the command verified the OpenUtau USTX/score/render receipts and reproduced
all 187 Python audit prompts (four short onsets, two isolated quiet slots).
The maximum per-note RMS difference was below 2.3e-8. A changed cached dry
digest failed before output. The owning project retains the reports and
cache manifest; this verifies technical parity, not audible naturalness.

Rust `mix-passage` reuses the verified dry-score/render chain and rejects
changed backing bytes before output. The private Guajiro English passages
matched the Python mix frame counts and prelimit peaks at 44.1 kHz stereo.
Their decoded samples differed by no more than one 24-bit PCM step; the WAV
headers and some quantized values therefore produce distinct file hashes.
Synthetic Rust tests cover the exact passage offset, mono-to-stereo vocal
copy, peak scale and incompatible rate or vocal length. The owning project
retains the private mix receipts and PCM parity measurements.

Rust `assemble-song` verifies each passage source/render/mix chain, full-song
backing identity and complete, nonduplicated source-event coverage before
writing one PCM24 audition. The private Guajiro English job covers 188 events
on a 150-second stereo clock. Its 6,615,000 frames, prelimit peak and scale
match Python; decoded samples differ by at most one 24-bit step (RMS 5.31e-8).
A changed backing hash failed before output. This is render parity, not a
musical score or vocal-quality validation.

Rust V2 parallel-role assembly has focused unit checks: different roles may
overlap while one role cannot overlap itself; a passage role must match all
cached score-note lanes; and two overlapping mono dry stems sum on one backing
clock with the expected prelimit peak. A complete synthetic two-role job now
passes through two Rust `mix-passage` receipts and one V2 `assemble-song`
receipt. It rejects a conflicting role, substituted mix receipt and changed
backing before writing output. This fixture uses generated tones and a synthetic
fixture engine. No real-engine V2 duet, browser playback or human listening
result exists yet.

The selected-notation word-clock fixture binds three lyric events to an
owner-selected rhythm report, score and receipt. The matching set passes;
changed event duration, changed source location and a word that skips an
intervening lyric event fail. The owning CAIMITOS
project holds the private score-based Cantaré and Pregón cubano word sets and
the cross-song reports. These are notation-relative review features, not
recording-alignment evidence or accepted score edits.

The rhythm-corpus parser accepts a balanced MusicXML backup/forward pair used
to position a direction in one vocal measure. Synthetic checks reject a
missing forward movement and a note encountered while the cursor is displaced.
The owning project ran a pinned OpenScore Spanish research reference through
the Rust command against selected Cantaré; the output inventories 62 external
lyric events at 55 quarter beats/minute and remains research-only. Its source
audit excluded a catalogue row whose downloaded score names another work.

The `research-notation-beat-clock` fixture verifies an unmarked-tempo score,
source record and CC0 rights snapshot before comparing a 1:3 quarter-beat word
with second-clock references through the dimensionless stressed share. It
rejects a substituted non-CC0 record. The owning project's real *La Cucaracha*
pilot retains every score lyric event, 12 conservative two- or three-syllable
candidate words and cross-song reports; those reports are review evidence, not
absolute timing or vocal-quality measurements.

The MusicXML corpus fixture now proves an explicit 2/4 verse selector, separate
word streams, a gap that breaks an unfinished word, rejection of an ambiguous
unselected layer, and rejection of duplicate syllables under one verse number.
It also rejects two verse numbers appearing on separate notes without a selector.
The research word-clock fixture rejects a verse binding that differs from the
source rhythm report. The owning project's *La Paloma* score exercises the
first verse from pinned public bytes and preserves verse two as rejected source
evidence where two notes each repeat its verse number. This tests safe layer
selection, not lyric authority, vocal naturalness or score approval.

The Rust singer binder now checks selected USTX note position and duration in
the same 960-tick/second clock used by score preparation, in addition to lyric
and pitch. The synthetic single-lane and two-lane fixture passes unchanged
binding and rejects a changed score duration or a one-tick displaced note.
This proves job transfer integrity, not accuracy of the source score.

The campaign fixture checks source inventory identity, report/job binding,
coverage and duplicate rejection. The owning project's real run covers 31
numerical songs and retains one unresolved performed-form review entry.

The reference-crosscheck fixture joins one synthetic current-score word to a
research-notation reference, checks a joint listening lead and rejects a
substituted target source. The owning project's 31-song run exercises all 240
retained external-reference word comparisons and reveals 56 different target
shares despite identical selected audio. The crosscheck cannot decide which
clock or score is musically correct.

The transport fixture binds an unmarked score to a separate selected quarter
pulse, converts two note spans to seconds, and rejects a missing decision
excerpt or substituted score. Private selected-transport evidence is required
before the result can describe a real song; threshold counts alone do not
establish singability.
The recording comparison fixture also checks two ordered acoustic events and
their review flags, including a timing ledger without its own source-audio
field. The clock set still binds the exact source and song. The private 32-song
campaign audit covers 27 transport-compatible current scores; candidate timing
boundaries and selected score edits remain unverified by this fixture.
The fixture now also preserves each timing ledger's schema and status in the
transport report. The owning project's Olas case demonstrates why this is
needed: a performance-score ledger can carry unflagged events yet cannot serve
as independent acoustic timing evidence.
