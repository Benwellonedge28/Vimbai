# Ownership

This file owns the root Clippy configuration boundary, currently deliberately empty of lint exemptions.

Pinned source: [clippy.toml](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/clippy.toml); SHA-256 `c1583f9dfa7357f8f0a092c384250e48284afe3cdeb4a854f2cecb42afa9efe9`. This is a documentary contract, not an executable change.

# Does not own

This file does not own compiler semantics, runtime proof, security waiver approval or permission to suppress warnings merely to pass CI.

# Invariants

- The checked-in file intentionally configures no exemptions. Root Makefile delegates to Clippy with warnings denied.
- New exceptions require narrowly reviewed rationale, exact lint and affected scope; a blanket allow is not equivalent to resolving the finding.
- A clean result must be bound to actual targets and toolchain, not inferred from an empty configuration.

# Integration

```text
Rust workspace and resolved Clippy
   ↓
clippy.toml default policy
   ↓
workspace lint findings and CI gate
```

Existing owner contracts: [docs/trust-ci/workflows/ci-main.yml.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/docs/trust-ci/workflows/ci-main.yml.md); [rust/Cargo.toml.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/rust/Cargo.toml.md).

# Scalability

No semantic limit is imposed on crates, targets and lint findings. Apply resource budgets at the tool execution boundary, retaining complete coverage or explicitly partial result.

# Determinism

Pin lint release, feature set, target set, configuration bytes and source version; output order may vary, normalize findings by path and lint code.

# Resource safety

Avoid writing code or modifying exemption lists during review; cap diagnostic collection without hiding omitted counts.

# Errors

Missing tool, unknown lint, invalid config, warnings-as-errors, cancelled run and incomplete target coverage remain separate.

# Serialization

Record config digest, lint ID, path/range, severity, reviewed exemption reference if any, tool version and coverage; do not store sensitive code excerpts unnecessarily.

# Testing

Proposed acceptance (NotRun): Use a synthetic actionable warning with the empty configuration and denied warnings; ensure exit is nonzero. A proposed unrestricted exemption must not be accepted as a valid fix.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
