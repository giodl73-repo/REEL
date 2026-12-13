# Portfolio project and workbench integration

Use `projects/<id>/` for a named project. Its directory contains its own source, build entry points, tests, licenses, and evidence. Register each import in [the project catalog](projects/catalog.json) using `portfolio.project-catalog.v1`.

| Field | Meaning |
| --- | --- |
| `id` | Stable, human-recognizable project ID used in the launcher URL |
| `label` | A short description of the project |
| `path` | Project directory relative to the destination repository root |
| `source` | Public destination source URL |
| `workbench` | Verified browser entry point, or null for a source-only project |

The [shared launcher](https://giodl73-repo.github.io/NETWORK/) uses the catalog to route browsers to independently built project workbenches. Keep the project's inputs, Rust/WASM module, evidence, and outputs together. A browser release needs an accessible title, a readiness or error state, and reproducible scenario or build provenance. Preserve existing workspace boundaries, source access rules, share URLs, and downloads.

For a cutover, pin the source tree, exercise the original project checks from the new directory, and verify the public route and one representative interaction. For a reusable crate, also exercise an existing downstream consumer. Record exceptions before declaring the cutover complete.

## Shared operating rules

Follow the [portfolio project-hosting standard](https://github.com/giodl73-repo/giodl73-repo/blob/main/docs/project-hosting-standard.md). Keep the [project index](projects/README.md), [catalog data](projects/catalog.json), and [review roles](.roles/ROLE.md) in sync. Record the validation command, source revision, result, and outstanding evidence for changed public contracts.

## Assembly and production acceptance

Apply [CHARTER's workbench contract](https://github.com/giodl73-repo/CHARTER/blob/main/contracts/workbenches.md)
to browser releases and its [deliverable checks](https://github.com/giodl73-repo/CHARTER/blob/main/contracts/repo-setup.md#pick-the-check-that-fits-the-deliverable)
to source-only production tools. Record the public entry point, fixture and
rights scope, source and runtime revisions, expected result, and observed
evidence in the owning acceptance record.

- Run a useful task on a permitted fixture. In a browser, verify the
  launcher, standalone view, mobile keyboard action, and compiled engine.
- Exercise a rejected input or interrupted task. Verify the stale output is
  unavailable and check the current report or artifact after recovery.
- For a cross-discipline handoff, identify the actual input, receiving
  tool, and retained output. Record the boundaries of software validation,
  creative decisions, source rights, and release approval.

See the [assembly](docs/acceptance.md) and
[PERFORM](projects/acceptance/perform.md) acceptance records.
