# Production board architecture

The read-only board separates exact reference rules and derived queries from
browser interactions. Film, comic and spoken projections still use the existing
board contract. This is a local component boundary, not a new catalogue, storage
engine, execution API or registration contract.

## Current ownership

| Component | Owns | Inputs and effects |
| --- | --- | --- |
| Rust projections and board validation | Native identity, language clocks, exact artifacts, declarations | Existing native records and pinned source; unchanged by this refactor |
| Windows host / Unix snapshot host | Scoped transport and sanitized observations | Explicit embedded resources and guarded media access |
| `board-references.mjs` | Picture, comparison and recording reference construction/resolution | Explicit `{data, pin, language}` context; no browser state, DOM or I/O |
| `board-index.mjs` | Language-local joins, search fields and derived indexes | Sanitized board metadata; no media reads or project writes |
| `board-cues.mjs` | Persistent cue rows, audition players and playback controls | Explicit current query data, selected-audio pause boundary and view callbacks |
| `board.js` | Navigation, dialogs, clipboard, focus, selected playback and board rendering | Captures current context at the UI boundary; applies resolved targets |

Reference resolution returns current exact board objects or throws an explained
error. It never navigates, fetches media, approves, selects or substitutes an
asset. The UI revalidates after the paste dialog closes before applying a target.
Comparison views explicitly pass their captured snapshot context when copying.
Selected-take clocks remain distinct from returned-audition playback clocks.

The index cache retains only the current board pin and observation basis, with
at most one projection per declared language. Returning to a language reuses its
index instead of repeating search normalization and joins. A changed pin or basis
drops every cached language. This relies on the host's existing contract that a
basis identifies its sanitized observation; a revision counter alone is not a
content identity. Derived indexes borrow board objects and must be treated as
read-only. Rendering and reference validation do not mutate those objects.

Both hosts serve the modules as explicit embedded JavaScript resources under
the existing session capability. Module paths are fixed in the application,
with no filesystem or record-authored module resolution. The browser uses native
ES modules; a bundler or framework is not required.

## Persistent recording playback

`board-cues.mjs` reconciles current-language cue groups and auditions by stable
cue/language/semantic/task/exact-asset identity. Asset property order and display
labels do not change that identity. Unrelated observations update row text and
copy controls in place, retaining player elements, buffered media, position and
playback. Selected-context changes refresh audition references independently of
the audition's media clock. The selected dock resets and pauses when its exact
take, clock or preview changes, even when the preview URL stays the same.

Search and scene scope hide existing groups without detaching their players.
The audition banner remains available across tabs and filters, with Show and
Pause/Resume controls. A language change or removed/changed/ambiguous audition
pauses and unloads its old player and explains the interruption. Restored or
replacement media starts paused. Retained DOM is limited to cues and auditions
still declared in the current language; removed identities are disposed, and
never-visible filtered groups are created only when revealed.

Insertion avoids moving unchanged nodes. Reordering uses `Element.moveBefore`
when available to preserve media state; on older browsers an affected active
player is paused with an explanation. This compatibility fallback never
restarts a recording. The cue component has no selected-clock seek operation.

## Targeted board updates

Scene groups and shot cards retain their roots through observations. Card titles,
task labels, preview badges and version controls update independently. Exact
asset/preview identity determines whether an image is replaced; adding a version
or updating a task does not reload the existing selected picture. Collapse and
filtering still dispose unrendered cards, keeping their prior lazy behavior.
Retained handlers resolve the current unit before navigation or version viewing.

The inspector compares its displayed and copied dependencies: current item and
language, visible versions, chosen version, source context, cue/review spans,
transcript/rate, targets and related approval evidence. Unrelated observations
leave its controls intact. Relevant changes reconcile rebuilt details while
keeping an unchanged exact preview connected, preserving an expanded Source &
lineage disclosure and any still-declared panel target on the same item/language.
Approval references remain subject-specific and authority remains unverified.

Activity rows and overview buttons are keyed by current task/review identity.
Their displayed text updates in place, and review buttons resolve current queue
actions. Removed identities leave the maps; removing a focused activity row moves
focus to the activity heading. Explicit Refresh retries failed card/inspector
images in their existing elements, without refreshing frozen comparisons.

This reduces DOM and media churn. It still visits visible metadata during a
render and does not establish a delta protocol or large-project windowing.

## Next architectural increments

These are proposed follow-ups, not implemented guarantees. Deliver each with
focused qualification before broadening it.

1. **Coalesce observation and header work.** Separate observation acceptance from
   render scheduling, merge redundant refreshes and preserve unchanged header
   controls. Keep source/basis ordering, frozen comparisons and reference
   validation against the latest accepted basis explicit.
2. **Bound visible work.** Measure large synthetic boards before choosing scene
   windowing or paging. Set budgets for rendered nodes, index work, preview
   requests and playback continuity. Preserve accessible navigation to offscreen
   targets and reveal exact imported references. Current collapsed-scene laziness
   does not establish episode-scale qualification.
3. **Share view capabilities across formats.** Keep exact assets, candidates,
   source context and observations common. Add format adapters for presentation
   labels, target navigation and media controls only where actual behavior
   differs. Avoid a speculative universal entity or action schema.
4. **Qualify catalogue handoff.** Reuse the reference resolver at the local view
   boundary when a trusted registration/launch contract exists. Tool enrollment,
   return navigation, public receipts and executable actions require their own
   upstream contracts; pasted private references do not provide them.

## Qualification

`node --test crates/reel-workflow-ui/tests/board-model.test.mjs` exercises the
domain modules without a browser or Rust build. Frozen fixtures check that
builders, resolution and indexing work without mutating board metadata; cases
cover exact assets, ambiguity, legacy identities, language clocks and cache
invalidation. The tests do not establish native source validity or media custody.

The browser suite runs those checks before real-host interaction tests. Native
Rust transport tests check capability scoping and JavaScript MIME types for the
new modules. Browser checks retain responsibility for playback, dialogs, focus,
clipboard, real returned media and desktop/narrow layouts. Windows execution
does not qualify the Unix-only snapshot transport tests.
