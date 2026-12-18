# CONSTELLATION CS-07: second-format capability qualification

The existing reader boundary already admits picture/comparison references for
comics and recording references for spoken editions. This change qualifies the
shared boundary with a second native media format, without adding another
envelope, launching protocol or collection-specific product behavior.

Owner tests now exercise film and spoken selected/candidate recording references
under three collection identities. Collection names do not choose behavior.
Exact cue/asset/clock rules remain common: an unobserved candidate refuses,
an observed unique candidate can resolve, duplicates and changed selected clocks
refuse, and candidate resolution never rewrites the selected cue or its clock.

The real-host browser suite starts a separate native spoken board using the
existing generated bilingual sample WAVs. Both languages launch by the same
Folio fragment/envelope, reveal the native recording and cue tab, retain paused
playback, verify audio bytes and copy exact recording/return context at 390px.
The original board bytes, selected recordings and cue metadata remain unchanged.
The helper closes its owned native host before the parent suite removes files.

The Folio companion extends CS-06's actual HTTP/installation/browser fixture:
one exact synthetic entry with two delivered WAVs and two registered recording
targets uses the shared Review picker, handoff, launch, native host and return UI.
It verifies both language clocks/durations/bytes, native-session reuse, portable
copy fallback and edition/focus restoration; unobserved candidate data refuses
without an audition or selected-clock edit. No Folio product source changes.

Windows checks on 2026-12-18:

- `npm test` in `crates/reel-workflow-ui/tests/browser`: 30 Node tests and the full
  actual-host Edge suite pass, including the new native spoken helper and
  existing selected/audition clock and lifetime regressions.
- Folio `npm run test:reader-integration`: all seven actual-host Edge cases pass.
- Whitespace checks pass. No Rust implementation changed; the compiled native
  owner remains CS-04a `da7dab833d001d307f53ebd2dd7126ca964c8ceb` with its recorded
  formatting, Clippy and native tests. Folio pins that executable/source boundary.

An initial new owner-test draft changed the collection on the outbound item
without changing its item return; the owner contract correctly refused it. The
fixture now keeps both identities consistent, and the complete suite passes.

This qualification does not prove a real spoken producer mapping, new creative
acceptance, original pilot art access, actual two-device delivery, Unix/Android
runtime or remote publication. Those remain separate adoption/release gates.
Applied `codex-review` using the established read-only manual-agent fallback;
the configured CLI previously failed `model_not_found`, without model/account
retries. Final cross-repository manual review found no actionable issues.
Syntax and whitespace checks pass.

The final completion audit additionally reran native formatting, all-target
Clippy with warnings denied and the 12 library + 19 board tests; all pass.
