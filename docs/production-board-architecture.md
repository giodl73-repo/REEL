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
| `board.js` | Navigation, dialogs, clipboard, focus, playback and rendering | Captures current context at the UI boundary; applies resolved targets |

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

Both hosts serve the two modules as explicit embedded JavaScript resources under
the existing session capability. Module paths are fixed in the application,
with no filesystem or record-authored module resolution. The browser uses native
ES modules; a bundler or framework is not required.

## Next architectural increments

These are proposed follow-ups, not implemented guarantees. Deliver each with
focused qualification before broadening it.

1. **Keep media alive through unrelated observations.** Reconcile cue rows and
   audition players by cue/language/task/exact-asset identity. Retain player
   elements and playback only while that identity is unchanged; pause and explain
   removed or replaced media. Check element identity, current time, focus and
   request counts through real journal updates, search and scene navigation.
2. **Update affected sections.** Separate observation acceptance, derived-state
   invalidation and rendering. Compare stable item identities before rebuilding
   cards, inspector, cues or activity; coalesce redundant refreshes. Preserve
   frozen comparisons and reference validation against the latest accepted basis.
3. **Bound visible work.** Measure large synthetic boards before choosing scene
   windowing or paging. Set budgets for rendered nodes, index work, preview
   requests and playback continuity. Preserve accessible navigation to offscreen
   targets and reveal exact imported references. Current collapsed-scene laziness
   does not establish episode-scale qualification.
4. **Share view capabilities across formats.** Keep exact assets, candidates,
   source context and observations common. Add format adapters for presentation
   labels, target navigation and media controls only where actual behavior
   differs. Avoid a speculative universal entity or action schema.
5. **Qualify catalogue handoff.** Reuse the reference resolver at the local view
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
