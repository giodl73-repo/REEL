# Synthetic two-lane song fixture

This four-second generated song exercises the first workbench requirement with
no project media or human voice. It has five timed events, a male phrase and a
female repeat. `n2` is a 70 ms syllable. The written score proposes F♯4
(MIDI 66) for `n5`, while the sounded tone and disclosed truth are A4 (MIDI 69).
The analysis must flag that disagreement without declaring an automatic score
correction.

Generate it in a disposable folder:

```powershell
py fixtures/synthetic-two-lane-v1/build.py --out <fixture-output>
py -m perform validate <fixture-output>/session.json --cache-root <fixture-output>/cache
py -m perform serve <fixture-output>/session.json --candidate <fixture-output>/candidate.json --cache-root <fixture-output>/cache --port 8770
```

The builder emits MusicXML, generated WAVs, a cache-backed session, candidate,
review events, and `truth.json`. Repeated phrase labels and the singer handoff
are visible in the editor. The tones are simple sine waves; this fixture tests
the product contract and defect display, not singing naturalness.
