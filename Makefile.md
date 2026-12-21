# Ownership

This file owns the root developer command facade: one named target maps to the existing Cargo, Flutter, shell preflight or xtask invocation with the actual exit result.

Pinned source: [Makefile](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/Makefile); SHA-256 `1bf4085034d0b50e9ece6072bcde9a1f83a033f10435d98bfdd29768c69f5b81`. This is a documentary contract, not an executable change.

# Does not own

This file does not own crate algorithms, test assertions, generated catalogue contents, live deployment or CI gate waivers. The delegated tool owns its effects.

# Invariants

- Keep the declared target/help/phony sets consistent; the default help is not build evidence.
- Existing `CARGO`, `MANIFEST` and `XTASK` resolve the workspace under `rust/Cargo.toml`. Preserve routing rather than introducing a second implementation.
- `preflight` delegates to scripts/preflight.sh; `test` runs the workspace; `fmt`, `clippy`, `flutter-test` and `build` are distinct operations. The release build names vimbai_api and vimbai_local.
- Catalogue, routes and OpenAPI targets may regenerate files; classify those effects before execution. `deploy` delegates to an xtask validation command, not a production rollout. Nonzero delegated status must not be masked.

# Integration

```text
developer or CI invocation
   ↓
Makefile target facade
   ↓
Cargo / Flutter / xtask / scripts/preflight.sh
```

Existing owner contracts: [rust/xtask/src/makefile.rs.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/rust/xtask/src/makefile.rs.md); [rust/xtask/src/preflight.rs.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/rust/xtask/src/preflight.rs.md); [scripts/preflight.sh.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/scripts/preflight.sh.md).

# Scalability

No semantic limit is imposed on eligible workspace crates or target invocations. Let the delegated program enforce bounded native concurrency and resource budgets; expose output progressively.

# Determinism

Pin checkout, target, resolved tool editions, workspace manifest, command arguments, environment profile and input digests. Generation equality requires comparing output bytes, not successful exit alone.

# Resource safety

Preserve fail-fast command semantics, respect cancellation, do not invoke regeneration to review immutable evidence, and avoid secrets in command output.

# Errors

Unknown target, missing tool, invalid manifest, dependency failure, cancelled command and nonzero gate are distinct; no successful aggregate on incomplete steps.

# Serialization

Record target, resolved command identity, input commit, tool versions, start/end, exit status, and output digest; do not serialize credentials.

# Testing

Proposed acceptance (NotRun): Run help and static target consistency against a synthetic removed help entry; xtask makefile must detect mismatch. Inject a failing delegated lint and verify make returns failure rather than success.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
