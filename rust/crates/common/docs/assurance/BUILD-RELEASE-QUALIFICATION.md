# Build, compilation, packaging and release qualification

Batch 74 — proposed design; no executable qualification.

## Source evidence

Pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`. Fresh retrieval: `rust/Cargo.lock` blob `f18240a9173546168c3a8c7bb6f2222e8e315d55` (header and initial entries inspected); `rust/Cargo.toml` blob `b509c6f4df352a5d178b678eb7affce1419792e9`; `rust/crates/common/Cargo.toml` blob `e18af7884027933ae32f74721af173324037c3f8`. Lock format 4; registry checksums present; resolver 2; edition 2021; LTO true, codegen-units 1; native Python workspace separate. Common declares serde, serde_json, bigdecimal. No explicit Common feature section. No full lockfile audit or latest HEAD comparison.

## Contracts

### BR-01 — Workspace integration

Requirement: Register each approved package explicitly; preserve facade direction and separate native workspace.

Failure: Reject unregistered or cyclic package.

Acceptance evidence: cargo metadata --locked --format-version 1; compare approved graph.

### BR-02 — Toolchain compatibility

Requirement: Record exact rustc/Cargo versions, target and minimum supported version after qualification; lock v4 support required.

Failure: Reject unsupported toolchain before build.

Acceptance evidence: Build with pinned and declared minimum toolchains.

### BR-03 — Lockfile governance

Requirement: Review generated lockfile diff, registry sources, checksums and feature resolution; never hand-edit.

Failure: Reject unexpected resolution or checksum mismatch.

Acceptance evidence: cargo check --locked; verify lockfile unchanged.

### BR-04 — Reproducible builds

Requirement: Record source commit, toolchain, target, flags, environment and dependency digests; normalize paths and timestamps where supported.

Failure: Do not attest reproducibility on mismatch.

Acceptance evidence: Two clean isolated builds; compare artifact digests and explain any variance.

### BR-05 — Cross-compilation

Requirement: Qualify supported host/target pairs including Android, iOS and desktop/server targets as applicable; no implicit native Python dependency.

Failure: Mark unsupported target explicitly.

Acceptance evidence: Compile and execute portable vectors on target or qualified emulator.

### BR-06 — Feature matrix

Requirement: Enumerate supported feature sets; correctness invariants mandatory in all sets.

Failure: Reject incompatible combinations at build time.

Acceptance evidence: Check default, no-default and supported combinations; inspect feature graph.

### BR-07 — Dependency security

Requirement: Inventory resolved dependencies, licenses, advisories and build scripts; review provenance and exceptions.

Failure: Block release on unresolved policy violation.

Acceptance evidence: Produce SBOM and dated advisory scan with reviewed exceptions.

### BR-08 — Offline builds

Requirement: Prepare verified dependency cache or vendor bundle and toolchain before disconnecting.

Failure: Fail explicitly if dependency missing; never silently fetch.

Acceptance evidence: cargo test --frozen in network-disabled clean environment.

### BR-09 — Release profiles

Requirement: Measure LTO and codegen settings against target-specific memory, latency and size budgets.

Failure: Do not weaken arithmetic or safety to meet budgets.

Acceptance evidence: Compare debug/release semantic vectors and record build resource metrics.

### BR-10 — Package integrity

Requirement: Bind artifact digest to source, target, features, lockfile and test evidence; signing belongs to release infrastructure.

Failure: Quarantine unverifiable artifacts.

Acceptance evidence: Verify manifest and attestation independently before installation.

### BR-11 — Consumer compatibility

Requirement: Compile all direct and transitive consumers against migrated facade; retain legacy API only with explicit deprecation.

Failure: Block release on failing consumer or changed financial semantics.

Acceptance evidence: Workspace checks plus ledger and wire conformance without changing ledger ownership.

### BR-12 — Independent verification

Requirement: Separate build producer and verifier; retain commands, exit codes, logs, digests and exceptions.

Failure: No readiness promotion on missing evidence.

Acceptance evidence: Independent replay of release gate with identical declared inputs.

## Specialist qualification matrix

Every foundation inherits BR-01–12; additional portable vectors below. All remain unexecuted.

| Foundation | Target-independent acceptance vector |
|---|---|
| Currency | Historical denomination and exact conversion |
| Units | Rational conversion and dimension mismatch |
| Calendar | Leap date and timezone edition |
| Jurisdiction | Authority precedence and validity |
| Standards | Edition adoption |
| Classification | Crosswalk ambiguity |
| Commodities | Grade identity |
| Internationalisation | Locale-independent canonical bytes |
| Financial instruments | Cash-flow schedule |
| Contracts | Obligation schedule |
| Economic events | Occurrence identity |
| Market data | Equal-date observation selection |
| Valuation | Measurement replay |
| Financial mathematics | Solver convergence and failure |
| Statistics | Deterministic reduction |
| Actuarial | Cohort projection |

## Ownership and sequencing

Common owns portable source contracts and vectors; workspace maintainers own manifests and lockfile; infrastructure owns CI, signing, packaging and distribution; Runtime owns deployment admission; Ledger Core retains authoritative ledger verification. Gate sequence: metadata, locked check, lint, tests, feature/target matrix, offline replay, consumer conformance, SBOM and artifact verification. Proposed commands are not execution evidence. No new FC paths or edges admitted. Preserve OVL, CO, DA and FC registers. D4 remains unverified.


## Batch 75 — Migration qualification

MR-11 requires full supported target build and negative import checks before retirement. See `assurance/MIGRATION-LEGACY-RETIREMENT-QUALIFICATION.md` relative to Common root.
