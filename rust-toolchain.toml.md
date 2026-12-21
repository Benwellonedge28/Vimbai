# Ownership

This file owns the root rustup toolchain selection of stable plus rustfmt and clippy for repository developer execution.

Pinned source: [rust-toolchain.toml](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/rust-toolchain.toml); SHA-256 `2e26d8bb82d3cb9cd6556191303451207d67d298229fc796c87b9f2565820129`. This is a documentary contract, not an executable change.

# Does not own

This file does not own workspace edition, dependency lockfile, CI runner provisioning or claims that an unpinned stable channel produces identical binaries.

# Invariants

- Current channel is deliberately stable and unpinned; rustfmt and clippy are requested together. Resolve an actual compiler version for evidence.
- Keep workspace language edition in rust/Cargo.toml and distinguish it from compiler release identity.
- A toolchain mismatch between CI and local must be explicit, not silently treated as equivalent.

# Integration

```text
checkout plus developer toolchain resolver
   ↓
rust-toolchain.toml selection
   ↓
Cargo, rustfmt, clippy and CI evidence
```

Existing owner contracts: [rust/Cargo.toml.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/rust/Cargo.toml.md); [docs/trust-ci/workflows/ci-main.yml.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/docs/trust-ci/workflows/ci-main.yml.md).

# Scalability

No semantic limit is imposed on eligible host platforms and independent workspaces; compiler capability and available memory remain explicit runtime bounds.

# Determinism

The same TOML may select different stable releases over time. Record actual rustc/cargo/component versions and target; bit-for-bit reproducibility requires those resolved inputs.

# Resource safety

Only use approved toolchain sources; offline cache absence is an error, not permission to download packages. Do not elevate permissions to provision a compiler.

# Errors

Missing stable toolchain, missing component, unsupported target, failed resolution or version mismatch are separate results.

# Serialization

TOML is the authoritative declaration; evidence includes channel, resolved toolchain release, components and target, not secrets.

# Testing

Proposed acceptance (NotRun): Compare two synthetic build records selecting stable but resolving different rustc releases; mark reproducibility unverified, even if both compile.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
