# Ownership

This file owns the repository root Rust formatting configuration and its effect on workspace-wide source layout.

Pinned source: [rustfmt.toml](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/rustfmt.toml); SHA-256 `9fcfad466810a22c6a3b351d2850a15d16c116d645c21166dbddbf02ca565ae9`. This is a documentary contract, not an executable change.

# Does not own

This file does not own semantic Rust changes, toolchain installation, lint authority or generated file policy.

# Invariants

- Existing formatting edition is 2021; do not confuse it with the workspace compilation edition.
- Formatting policy changes constitute separate reviewed work, not hidden source changes.
- Formatting verification must not silently rewrite tracked files; an applied formatting run and a check are different effects.

# Integration

```text
Rust sources and resolved rustfmt
   ↓
rustfmt.toml policy
   ↓
formatted source or check finding
```

Existing owner contracts: [rust/Cargo.toml.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/rust/Cargo.toml.md); [docs/trust-ci/workflows/ci-main.yml.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/docs/trust-ci/workflows/ci-main.yml.md).

# Scalability

No semantic limit is imposed on workspace size or number of formatting inputs. Partition only when it preserves module context and a full check can establish coverage.

# Determinism

Pin rustfmt version, configuration, edition and source digest. Compare returned bytes with stable path ordering and preserve source semantics.

# Resource safety

Check using a disposable or read-only workspace; avoid formatting unreviewed source as part of documentary verification.

# Errors

Parse error, unsupported edition, missing formatter, differing output, interrupted run and incomplete coverage are distinct.

# Serialization

TOML edition value is explicit; evidence records mode, formatter release, input/config digest, changed paths and exit status.

# Testing

Proposed acceptance (NotRun): Submit synthetic source whose format differs under the selected rules; check mode must report difference without modifying the input; applied mode may change only reviewed source layout.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
