# Portable boards and trusted local previews

`reel.workflow-board.v2` is an additive path-free static board declaration.
It uses the same identities, artifact pins, languages, scenes, units, cues and
approval declarations as v1. Every `media` entry omits `path` (or uses an empty
path); live `tasks` must be empty. It is suitable for published edition snapshots.
It does not replace v1 boards with their existing absolute paths/live journals.
All existing byte, format, clock, approval-reference and identity checks apply.

A local binding supplies paths for one exact immutable v2 board:

```json
{
  "schema": "reel.workflow-preview-bindings.v1",
  "board_pin": "64-lowercase-hex-board-digest",
  "paths": {
    "sheet-001": "ABSOLUTE_MACHINE_LOCAL_PATH"
  }
}
```

The example uses placeholders. `paths` must have exactly the declared `media`
keys, with absolute paths and no `.`/`..` components. Unknown fields, a foreign
board pin, extra/missing keys, an unsupported schema or a changed binding digest
are refused. Binding control bytes are bounded by the existing 8 MiB control
limit. Binding files are trusted machine configuration, kept outside published
boards, mappings and Folio envelopes. They contain no commands or effect authority.

Start a host with explicit pinned inputs:

```text
reel-workflow-ui serve BOARD BOARD_SHA --preview-bindings BINDINGS BINDINGS_SHA
reel-workflow-ui serve-snapshot BOARD BOARD_SHA --preview-bindings BINDINGS BINDINGS_SHA
```

The guarded Windows host expects ordinary local control paths; use resolved
absolute paths when invoking it. `serve-snapshot` is the existing macOS/Linux
transport. This option composes with existing host options and can appear once.
Existing v1 commands and metadata check/inspect arguments remain unchanged.
An unbound v2 board can be checked/inspected as metadata without preview reads;
hosting refuses nonempty unconfigured preview declarations before opening a
socket. Passing bindings to v1 refuses rather than remapping its authored paths.

The binding resolver never rewrites the board. Native `Source` retains original
board bytes/pin and guards plus a separate private resource map; on Windows it
also retains the binding file and ancestor leases through viewer lifetime.
Binding media stays lazy: the existing ordinary-file, MIME, length, digest,
namespace and retained-reader checks apply when a preview is opened. No new
hydration, discovery, production, acceptance or publication is introduced.

The snapshot transport uses the same declaration admission and a private bound
resource map. Existing snapshot buffers/limits verify bytes, with no claim of
Windows namespace leases or native custody. Public state strips resource maps
on both transports. No local paths, binding pins or config file names are added
to exported references. The public `board_pin` remains the exact original board
digest; binding to another mount cannot change the selected logical identity.

The reader capability descriptor now advertises `board_schemas` (v1 and v2) and
`preview_bindings` (`reel.workflow-preview-bindings.v1`). These are additive
fields of `folio.reader-capabilities.v1`. Folio machine bindings negotiate them
before passing this fixed option. Data-only handoff/export still works without
an installed reader.

## Qualification

Windows tests demonstrate the same board bytes hosted with two independent
preview mount paths, equal public observations, the same exact asset pins and
verified picture bytes. They also check binding-file lifetime protection,
unchanged board bytes, path privacy, option admission, metadata-only v2 checks,
v1/v2 path and journal rules, missing/foreign/partial/extra/relative/changed
binding refusal, and the existing lazy preview boundaries. This is native
transport evidence. It does not by itself establish the full Folio browser
journey or actual access to producer media on two real devices.

The existing real-host Edge suite remains green over its v1 fixtures. The
macOS/Linux snapshot integration is source-wired here but was not executed in
this Windows environment. Producer mapping qualification remains a separate
consumer task; a portable board does not invent a native composition receipt
or convert a source assertion into creative acceptance.
