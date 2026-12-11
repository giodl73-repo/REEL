# Architecture V0

## Product boundary

PERFORM is an end-to-end singing workbench, not a single model. It owns the
local editing and processing runtime. Projects own their songs, people,
permissions, reviews, and released masters.

```text
owning project (recording, poem, score, permissions)
          | versioned manifest + local assets
          v
PERFORM import -> evidence/score editor -> validator -> engine host
          |                                         |
          +---- review events <---- render/mix <---+
          |
          v
owning project (candidate score, stems, comparison, receipts)
```

## Five components

1. **Document core.** Stable song, source, score, event, occurrence, word,
   syllable, phoneme, note, rest, singer-lane, language, and review IDs. An
   immutable import and versioned edits must coexist. Exact audio and score
   clocks remain separately identifiable.
2. **Local editor.** Engraved score and waveform share a clock. Users can
   inspect original mix, isolated vocal, and backing; correct note and lyric
   mappings; see evidence and uncertainty; and audition variants without
   overwriting source artifacts.
3. **Validator.** Compare performance evidence with written and proposed
   scores. Flag omitted/repeated text, wrong or unknown pitch, crushed words,
   unsupported gaps, phrase drift, role switches, and source/stem disagreement.
   It proposes corrections; a named human accepts or rejects them.
4. **Engine host.** A local job protocol accepts a versioned score and underlay
   and returns a dry vocal stem plus receipt. Multiple synthesis backends and
   future locally trained models are replaceable adapters. The registry binds
   model checkpoint, voice identity, languages, phoneme inventory, range,
   inference requirements, license/consent, and reproducibility parameters.
5. **Render and review.** Mix the dry vocal with an exact named backing,
   export synchronized A/B comparisons and defects by event ID, and produce
   a hash-bound manifest for the owning project. Full-song and chorus quality
   are evaluated by listening as well as machine screens.

## Interfaces and implementation decisions

- The first shared contract will be a path-independent JSON song session and
  render-job format with schema versions, full SHA-256 values, byte counts,
  explicit language and performer lanes, and source/score clock transforms.
- Audio and model bytes stay outside Git. An owning project may supply an
  approved local cache resolver; PERFORM must not assume a particular cache
  root or contact a remote service on import.
- MusicXML and MIDI are interchange formats, not the only truth. The event
  ledger preserves as-sung occurrences, phone timing, unknown notes, and
  review state that standard notation may not express cleanly.
- PERFORM's product runtime, document and score core, validator, editor server,
  engine orchestration, mixer, cache handling, and receipts are Rust targets.
  A singer engine may remain a separate process when its licensed runtime
  requires another language; PERFORM validates its inputs and outputs in Rust.
  The existing Python implementation is a prototype to migrate, not the
  product architecture. The first Rust boundary is `render-openutau`.
- REEL's existing sung-lyric alignment core may be called through a versioned
  adapter if useful. PERFORM must not copy REEL internals or require its film
  runtime. REEL remains a consumer of selected audio exports.

## Trust boundaries

Technical validation, composer score selection, lyric approval, singer consent,
and release permission are separate states. A render is an audition until the
owning project records those decisions for the exact version. A voice model
trained on a real person requires speaker-specific consent. The initial
CAIMITOS Spanish Goldens are generated performances and are not an English
voice-training corpus by themselves.
