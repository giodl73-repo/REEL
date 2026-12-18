# CONSTELLATION Wave 1 source publication

Published and verified on 2026-12-18. All ten implementation/qualification PRs
below are **merged into their repositories' main branches**. The two superseded
native PRs are closed, with their changes included in the accepted combined PR.
This documentation-only closeout records publication; it does not deploy or
install a native application.

## Accepted source

| Slice | PR | Published PR head | Accepted main commit |
| --- | --- | --- | --- |
| CS-01 | [Folio #17](https://github.com/giodl73-repo/folio/pull/17) | `eaeaaec1edddcae3766b2f825d2d7f467918e9ac` | `18e1199688d583edde6ac37429741877af7208f9` |
| CS-00 | [REEL #511](https://github.com/giodl73-repo/REEL/pull/511) | `275f143eebc34bfc9ab66ec8aede06f57d3cfae2` | `ed2821488ea685854f3820cb08713ac41345e044` |
| CS-02, CS-04a, CS-07 (native) | [REEL #514](https://github.com/giodl73-repo/REEL/pull/514) | `8b1e7ec2cb261df3075437b1ac01129e073a0d44` | `8362983844810b9e1e98b73f4d1670783dfc26d7` |
| CS-03 | [Folio #18](https://github.com/giodl73-repo/folio/pull/18) | `8fd7135bddedd43fb0e6e2388d7b36e8aa8984cb` | `75a95471abe59847c3314106d526fb3ede3d6cc0` |
| CS-04b | [Folio #19](https://github.com/giodl73-repo/folio/pull/19) | `7efac79b4bbed7c035bbc4da668cb8deb9f240e3` | `3287c1f730743b1f9109bf0dea2a671e23d403e9` |
| CS-04c | [Tidelight #865](https://github.com/giodl73-repo/tidelight/pull/865) | `d6934d9fd39ccc457a834dc51b51193b52610882` | `513e9e3472483a3e1c508f5f577f1668ef87f3c2` |
| CS-05 | [Octavo #7](https://github.com/giodl73-repo/octavo/pull/7) | `06b13aab4ac0ae6c97dd9e2ea16b15a3b059992e` | `f49f70ddf6d18a78e5a85e11d909f249c584744a` |
| CS-06 | [Folio #20](https://github.com/giodl73-repo/folio/pull/20) | `35f409e6826289ca0656bafe4060e059eff5ecac` | `a3eeed95fdcfcf059a9b77003407a21e97142b57` |
| CS-07 (Folio) | [Folio #21](https://github.com/giodl73-repo/folio/pull/21) | `942262960daa1cd8f37179894cbff16bcdc16dbf` | `f77c4337f5f43f710cda2d2d106323600a51366f` |
| Published-dependency qualification | [Folio #22](https://github.com/giodl73-repo/folio/pull/22) | `7495fe6d7082bb708086f22f5b82dca6a8086399` | `5ac3c2ea35cada5b4a4abf15f21313b1d0864e55` |

REEL requires linear history and allows squash/rebase merges. CS-00 was accepted
first; CS-02, CS-04a and CS-07 then shipped as one native reader-support outcome in
[REEL #514](https://github.com/giodl73-repo/REEL/pull/514).
[REEL #512](https://github.com/giodl73-repo/REEL/pull/512) and
[#513](https://github.com/giodl73-repo/REEL/pull/513) are superseded, not separately
merged. Their published source branches retain the reviewed checkpoints.
The Folio contract merged before the native owner; clients, producer registration
and integration companions followed the accepted native capability boundary.
The original slice dependencies describe implementation/fixture prerequisites;
the already-qualified local CS-06 fixture did not require a published Folio
client to compile the native owner. Final qualification uses accepted companions.

The accepted CS-00 tree equals its published head `275f143`.
The accepted native tree `8362983844810b9e1e98b73f4d1670783dfc26d7` equals
the locked PR head `8b1e7ec2cb261df3075437b1ac01129e073a0d44` exactly.
Ordinary Octavo and Tidelight merges retain their pinned source revisions as
ancestors. These checks connect the PR source pins to accepted main despite
REEL's squash policy; immutable producer receipts retain their original pins.

## Accepted-dependency qualification

Folio's [published-dependency record](https://github.com/giodl73-repo/folio/blob/main/docs/constellation-published-dependencies.md)
and `tests/browser/reader-roundtrip.sources.json` pin:

- REEL owner `8b1e7ec2cb261df3075437b1ac01129e073a0d44`.
- Explicitly rebuilt Windows debug reader SHA-256
  `67eb46cd4a4b9af896519c64936adb1fea7ccc6489289b09aca0f26730eba8e2`.
- Octavo source `06b13aab4ac0ae6c97dd9e2ea16b15a3b059992e`.
- Immutable producer artifact source `fd13f845a048fa873e27d2572f607caee321af91`.

After native, producer and catalog acceptance, the actual Folio HTTP/native/Edge
journey passed **7/7 in 28.5 seconds** using these exact dependencies. It covers
the historical pilot with absent original pixels, two independent synthetic
preview roots, verified response bytes, return/shelf/search/focus restoration,
portable entity return, refusal states, decoded path privacy and bilingual
spoken recordings. The test owns and closes its native processes through EOF.
The harness checks raw owner-module Git blobs and executable digest before
launch; no route mocks or substituted original pixels were introduced.

Publication also revalidated Folio Python **148** (11 existing skips), Node
**79**, ordinary Edge **74/74**; REEL formatting, all-target Clippy with warnings
denied, **12 library + 19 board** tests, Windows rebuild and **30 Node tests plus
the full real-host Edge suite**; producer **7 focused test groups**; four exact
producer/Octavo copies, the real PDF edition pin and all **28** registered
handoff/verify/encode targets with rebuilt native metadata admission.
Hosted checks passed before the accepted source PRs merged, including full REEL
native/portable/media gates, complete source-package qualification and the
applicable Folio browser/Android compilation checks. Android compilation and
portable native checks do not establish device runtime adoption.

## Issues found and resolved during publication

- The two-second audition fixture could loop to zero just before pause.
  `fd2484c` asserts paused state and establishes a known nonzero paused position
  before checking exact preservation across navigation. Full native browser
  qualification passes; playback/identity/reload assertions remain intact.
- Hosted source/legal staging measured **12,597,739 bytes**, exceeding its former
  12 MiB cap by **14,827 bytes**. `275f143` sets a bounded **13 MiB** complete-site
  allowance with matching delivery assertions and build documentation. The
  separate **512 KiB browser runtime limit is unchanged**. Complete hosted
  packaging, verification and independent delivered-source rebuild pass.
- Windows Git conversion changed pinned contract bytes (8,042 to 8,172 bytes).
  REEL `8b1e7ec` and Octavo `06b13aa` preserve the pinned source/artifact bytes;
  length/digest assertions remain unchanged. Simulated
  `core.autocrlf=true` checkouts reproduce all six REEL pinned files and all five
  Octavo review files exactly. Hosted Windows owner checks pass.
- Folio's old single result card could remain while a search made its grid
  inert. The follow-up waits for the existing `aria-busy=false` readiness signal
  before Enter-key activation, retaining the real keyboard journey.
- The first follow-up setup used the prior executable digest; the harness
  refused it. The lock now records the completed rebuild's actual digest.
  Failed CI/setup observations remain separate from the successful reruns.

Tidelight already protected hash-pinned source bytes. Its sparse checkout hid
the existing attributes file during an attempted extra rule; the original file
was restored exactly. The final accepted producer tree equals `fd13f845`
byte-for-byte. No successful production operation, creative selection, original
media or immutable receipt was rerun or changed. Source pushes used
`GIT_LFS_SKIP_PUSH=1`; no original media/LFS payload upload was performed.

## Review and remaining gates

The configured `codex review` had previously failed with `model_not_found`.
It was not retried through another model/account. Read-only independent manual
fallback reviews found no actionable issues in the publication fixes, ancestry
resolution, checkout rules and Folio lock/readiness follow-up. Producer work
received author review only under its no-general-delegation rule. No automated
clean-review or creative approval is claimed.

The [original completion audit](constellation-wave1-audit-2026-12-18.md) remains
the pre-publication source/fixture checkpoint; its historical binary/source pins
are preserved. This record closes remote publication and accepted-source
qualification. Separate gates remain: trusted installation outside the harness,
actual original PNG access, two physical devices/receiving-device readback,
audience access, Android/Unix snapshot runtime adoption, release/declared-limit
performance, real spoken producer adoption and any new creative acceptance or
production. Later waves **CS-08–CS-29 remain planned**.
