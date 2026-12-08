# PERFORM Context

PERFORM is a private, local-first singing studio under incubation in the Design
Labs family. `AGENTS.md` is the startup router; `README.md` states the product
promise; `PRODUCT_PLAN.md` sets scope; `context/waves/` records execution.

## Boundaries

- The owning project controls songs, lyrics, recordings, singer permissions,
  creative selection, and release. PERFORM owns generic editor and engine code.
- Imported recordings, draft scores, corrected performance scores, generated
  vocals, and mixes have distinct identities and review states.
- Synthetic fixture success is engineering evidence, never proof of a good
  performance or approval of a real song.
- REEL and SCORE exchange versioned artifacts with PERFORM. No runtime or
  private-data dependency is presumed.
- `docs/vtrace/` holds product requirements and evidence gaps; `.roles/` holds
  review lenses; `.pitfall/` indexes durable decisions and failure patterns.

## Validation

From this repository, run:

```powershell
cargo test --locked
py -m unittest discover -s tests -v
node --check perform/static/app.js
py C:/src/tracker/repos/standards-protocols/roles/tools/check_roles.py .
py C:/src/tracker/repos/standards-protocols/pitfall/tools/check_pitfall.py .
cargo run -q --manifest-path C:/src/tracker/repos/standards-protocols/pitfall/Cargo.toml -p pitfall-cli -- .
cargo run -q --manifest-path C:/src/tracker/repos/standards-protocols/vtrace/Cargo.toml -- .
git diff --check
```

These check document structure. Product behavior requires fixture tests and
human listening evidence after implementation exists.
