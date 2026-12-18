# CONSTELLATION Wave 1 completion audit

Objective: `deliver constellation wave 1`, under
[the canonical PR plan](../constellation-pr-plan.md). Audited 2026-12-18 against
current source, actual test results and exact committed dependencies.

Pre-publication audit result: CS-00–CS-07's **Windows source/controlled-fixture deliverables are complete
and locally committed**. No remote PR, push, merge, deployed release or original
pilot media availability is claimed. The plan explicitly defines source/fixture
completion separately from those external states and later product milestones.

**Publication follow-up:** remote source publication and final qualification against accepted dependencies are now complete. The [publication record](constellation-wave1-publication-2026-12-18.md) records actual PRs, source/main revisions, final binary/fixture pins and remaining external gates. This audit preserves its original pre-publication observations and historical pins.

## Exit requirements

| Original Wave 1 requirement | Authoritative evidence inspected | Result |
| --- | --- | --- |
| 1. Registered item opens exact declared board/target, language and edition/source pins through a trusted installation | Folio `tests/browser/reader-roundtrip.sources.json` pins native owner `da7dab833d001d307f53ebd2dd7126ca964c8ceb`, executable SHA-256 `a8fb2dd0720bf4b4c41b666629841440083e1a2241b4c925b29bb0000126dfbe`, Octavo `256747ffdc57a8750c58184b1cc803ef19b75027` and Tidelight `fd13f845a048fa873e27d2572f607caee321af91`. The actual Folio HTTP/installation/browser fixture reads exact Octavo Git blobs, projects the native PDF edition and launches the actual executable. Its pilot test selects original historical sheet 28 and copies the exact native reference/return, preserving language `und`, source and distinct board/edition pins. | Proven within Windows metadata/navigation scope. Original PNG requests explicitly fail rather than substitute test art. |
| 2. Return restores supported item/browse/shelf context, documenting device-local state | Actual-host desktop/mobile two-root tests create a shelf through the UI, apply actual local search, export and launch, copy return in REEL, then restore exact item edition, `localQuery`, shelf identity, Back and Review focus. Shelf IDs remain outside portable envelopes. The portable v2 test round-trips through the real service/host and restores `group=expeditions` in a different tab without local shelf context. | Proven. Folio `docs/reader-actions.md` and `docs/constellation-cs06-roundtrip.md` document private tab-local context and portable fallback. |
| 3. Missing installation, unsupported capability, changed board/source, unavailable edition and ambiguous target have tested outcomes without substitution | Actual-host suite covers missing and changed installation bytes, declared unsupported capability, duplicate exact mapping references, changed board/source handoffs rejected by both Folio launch and cold native receiver, refresh after refusal and unavailable Folio edition. Existing owner tests additionally cover unavailable/ambiguous targets, malformed envelopes and current candidate admission. | Proven. Disabled launch/copy where applicable, explicit messages and no substitute selection; exact export stays available for missing installation. |
| 4. Second format uses the same shared boundary without collection-ID dispatch | Folio's new spoken fixture registers both generated delivered WAVs with their actual edition hashes and exact bilingual recording targets. The same Review picker, endpoints, installation, host and return UI verify response bytes, duration/clock, paused startup, session reuse and return focus. REEL's owner matrix varies collection names across film/spoken; its native spoken helper verifies both languages with the same envelope/resolver. Neither repository changes product dispatch for CS-07. Existing full native suite retains selected/audition clock and lifecycle regressions. | Proven for controlled comic + spoken fixtures. Unobserved candidate refuses; selected metadata/clock stays unchanged. |
| 5. Two different fixture roots resolve the same logical selection; actual two-device access stays separate | Two distinct `mkdtemp` roots independently generate identical path-free board/target bytes. Each real Folio/native/browser journey selects the same exact target and verifies its separate synthetic PNG bytes. Public native state omits mount paths. Native CS-04 tests also cover the two-root resource boundary. | Proven on one Windows computer. No claim of two physical devices or original-media delivery. |
| 6. Relevant checks pass; dependent versions/PR state and remaining installation/live-device checks are recorded | Current Folio dedicated Edge suite passes 7/7; ordinary Edge 74/74, Python 148 (11 existing skips) and Node 79 pass at CS-06, with no later production changes. Current REEL Node 30 + complete actual-host Edge suite pass at CS-07. Native formatting/Clippy/library/board qualification is recorded at unchanged compiled owner CS-04a. Producer's seven test groups, source/receiver receipts and exact reproductions are committed; Octavo metadata/native/owner checks and staged raw bytes pass. Exact heads and local-only publication states are in the canonical ledger. | Proven at the stated source/platform scope. Release/Unix/Android/live-device gates remain explicitly unrun. |

## Required slices and named artifacts

| Slice | Committed deliverable and qualification |
| --- | --- |
| CS-00 | REEL `b5da4adf425b478e1b7fda9ecbb4c6abc640d188`: preserved performance foundation, focused/native/browser checks and measured-scope limitations in [baseline evidence](project-opening-2026-12-16.md). Release-build/declared-limit work remains CS-11. |
| CS-01 | Folio owner `0b313cd97cd5037ee1eacfea450262b16bbfb1d8`, evidence `eaeaaec1edddcae3766b2f825d2d7f467918e9ac`: bounded Python/JS envelope, schema, shared positive/refusal fixtures, compatibility rules and actual pilot inventory. Final owner tests also pass in the current Python/Node suites. |
| CS-02 | REEL `15f34196907441cbae2390f05ea25239a90d00e0`: pinned owner fixtures/module/provenance, admitted-board exact receiver, capabilities, paste/fragment and copy-return fallback. [Receiver evidence](constellation-cs02-2026-12-17.md); current full browser suite passes. |
| CS-03 | Folio `8fd7135bddedd43fb0e6e2388d7b36e8aa8984cb`: generic registered actions, rehashed exact mappings, trusted local command configuration, same-origin loopback launch, data-only fallback and return context. Original stubbed prepared-link test is supplemented by actual CS-06 host journeys, not relabeled as real-host evidence. |
| CS-04 | Native portable binding companion `da7dab833d001d307f53ebd2dd7126ca964c8ceb`; Folio local binding companion `7efac79b4bbed7c035bbc4da668cb8deb9f240e3`; Tidelight export `fd13f845a048fa873e27d2572f607caee321af91`. Source chain preserves original production snapshot `6ec640a89bdddf6d43d1dc85a4179481d0b4f547` and evidence checkpoint `b3b9a4d24b4fb1b0c0a035655f0c64f4b93a7947`. Actual native metadata admission and all 28 target resolutions pass. Original missing historical native composition receipt remains absent; the new static board admission does not fabricate that contract or creative acceptance. |
| CS-05 | Octavo `256747ffdc57a8750c58184b1cc803ef19b75027`: additive optional registration, four exact raw producer artifact copies and pinned provenance. Existing PDF catalog/native IDs/editions/producer records unchanged. All 28 handoff/verify/encode targets and real native metadata admission pass; independent metadata review clean. |
| CS-06 | Folio `35f409e6826289ca0656bafe4060e059eff5ecac`: actual service/native/browser harness and source lock; six dedicated cases plus existing repository checks pass. Role/validation details: Folio `docs/constellation-cs06-roundtrip.md`. |
| CS-07 | REEL `106b766a0d7a27f4581782f160d504cf42625d6f` and Folio `6529be8522053c1e2d560b67cb0da96aa8c00a8c`, privacy-proof follow-up `942262960daa1cd8f37179894cbff16bcdc16dbf`: second-format qualification and common exact recording/candidate/clock rules; [REEL closeout](constellation-cs07-spoken-2026-12-18.md), Folio `docs/constellation-cs07-spoken.md`. No product source changed after the compiled native owner/CS-06 checks. |

The actual pilot board SHA-256 is
`6aed15426a5cc43d9248a92864c6987902c2f76010d60fe61b928b3ce4b82bdc`;
mapping SHA-256 is
`bb7e9299f99d3be9ebb986e816459dab77ae569ca99ab60f61e03e3c71368e79`;
selected PDF edition is
`3195be432ae47386c0e002329337aae711a345ed75471cdd7565d42d53a9456a`.
Octavo's actual projected item pin, mapping edition and producer evidence agree.

Final audit revalidation also passed: native formatting, all-target Clippy with
warnings denied, 12 library + 19 board tests; all seven producer source/export
tests; all 28 registered pilot targets through the exact owner resolver (changed
source/board refusal retained); exact Octavo/producer artifact bytes and unchanged
existing catalog/modes/producer records; all 30 planning IDs, dependency order,
document links and ledger table continuity. Git diffs confirm the final CS-06/07
commits change tests/configuration/docs only after the qualified runtime owners.

The audit corrected a Windows-path blind spot in the browser privacy assertion:
decoded JSON strings/keys are now traversed and normalized for separator/case,
instead of searching stringified JSON with doubled backslashes. The effective
check covers the pilot, both roots and spoken state. Its focused manual review
was clean and the complete seven-case actual-host suite was rerun after the fix.

## Review and explicit unrun gates

The `codex-review` workflow used the established independent manual-agent
fallback for Folio, REEL and Octavo. The configured CLI previously failed
`model_not_found`; no alternate model/account retry or automated clean-review
result is claimed. Accepted source and harness findings were corrected and
focused/full relevant checks rerun; final manual reviews found no actionable
issues. Producer code received author review only, respecting its prohibition
on general delegation. Collection/asset/experience/production/release role
responsibilities are recorded in each closeout, without inventing staff or
creative approval.

At this pre-publication checkpoint, separate gates included publishing companion dependencies and opening/merging
remote PRs; final qualification against accepted published dependencies before
release; trusted installation outside this test harness; actual original PNG
availability and receiving-device readback; actual two-computer pilot; Android
harnesses requiring an unavailable JDK; Unix/snapshot runtime qualification;
release/declared-limit performance; real spoken producer adoption and any new
creative acceptance/production. These are not reported as completed. Later
waves CS-08–CS-29 remain planned, outside the bounded Wave 1 goal.
