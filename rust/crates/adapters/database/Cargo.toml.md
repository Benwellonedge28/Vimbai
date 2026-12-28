# File companion: Cargo.toml

**Exact source:** [rust/crates/adapters/database/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/Cargo.toml)

**Git blob:** `35d90cc6c2755b22a17c1848ec67758b1663deef` · 773 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](DATABASE-DESIGN.md).


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/adapters/database/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Observed pinned source `rust/crates/adapters/database/Cargo.toml:2` (`name = "vimbai_store"`): The database adapter declares its own package identity in its Cargo manifest.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Require exact transaction fence, owner readback and verified archive bytes before target activation.

Reconciliation rule: Retain declared adapter package and provider configuration identity independently of actual backend availability and conformance outcome.

# Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/adapters/database/Cargo.toml
   ↓
effect owner or authorized recovery reader
```

# Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

# Determinism

Pin normalized configuration bytes and precedence; no guess on unknown required keys.

# Resource safety

Bound bounded validation before allocating or provisioning; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

# Serialization

Preserve native format, comparison rules and approved schema/version. Do not persist secret values in the design.

# Testing

File-specific proposed acceptance (NotRun): Mock workspace declares store adapter package and one provider metadata reference with no backend results; mark conformance NotRun.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0607 · rust/crates/adapters/database/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml.md)

Source Git blob: 35d90cc6c2755b22a17c1848ec67758b1663deef. Companion SHA-256: ee41034921310eb3aaadd2f2329791d94be82a7b58004fcfbcdb40f845c64245.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml): vimbai_store. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml#L9)
- [dev-dependencies, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml#L19)

### Implementation boundary

**Preserve:** Require exact transaction fence, owner readback and verified archive bytes before target activation.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Cargo.toml — implementation contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Cargo.toml — implementation contract

Source: `rust/crates/adapters/database/Cargo.toml`. Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `66239ab975d89d74e8ba8c2e9ca94e25f8eb3879`. Complete source inspection; proposed D2 candidate, unclaimed local draft. D4 requires consumer and backend reconciliation.

### Authority and observed manifest
Package vimbai_store inherits workspace version, edition, license and authors. Dependencies: neo4j 0.2, vimbai_common local path ../../common, workspace serde and serde_json, rusqlite 0.42.0 bundled, postgres 0.19 with with-serde_json-1. Dev: tempfile 3, vimbai_test_support ../../../tests/support. Description still says Neo4j-backed although choose.rs selects PostgreSQL. Manifest has no explicit feature partition. Bundled SQLite is a native dependency, not proof of an entirely Safe Rust dependency tree.

### Proposed dependency contract
Retain existing package identity and workspace authority. Update description to backend-neutral scoped persistence. Proposed features `sqlite`, `postgres`, `legacy-neo4j`, `test-support` (names provisional); default feature set must be selected only after workspace consumer and deployment build review. Map each optional dependency to its owning backend; gate module exports and adapter construction consistently; preserve existing builds during transition. Core semantic interfaces, schemas and error types cannot depend on a driver type. Common owns Money and shared primitives. Dev-only fixtures must not enter production builds. No backend selection by incidental compiled feature; choose.rs requires explicit deployment configuration and verified capabilities. Do not introduce new dependencies until lockfile, license, advisories, target compatibility and actual API requirements are reviewed.

### Build and operational invariants
For each supported target record exact toolchain, feature set, lockfile digest, native library provenance, SBOM and build/test results. Verify minimal core, each backend, supported combinations and workspace consumers; offline build from approved dependency cache. Forbid unsafe code in first-party Rust; audit and isolate native/unsafe dependency boundaries, including bundled SQLite. No claim of pure Rust for native SQLite. If policy requires all transitive code Safe Rust, select replacement only after equivalent durability and portability conformance. Resource policies runtime-configurable, not compile-time business ceilings. Dependency failure affects only selected adapter/profile; unsupported combinations fail explicitly. No automatic database fallback. Upgrade through compatibility tests, migration rehearsal and rollback-safe release evidence.

### Acceptance criteria
1. Package identity and workspace metadata remain compatible.
2. Core build does not require an unselected driver after feature migration.
3. Each supported backend compiles and passes shared conformance suite.
4. Unsupported feature/profile combination fails explicitly.
5. Legacy Neo4j support cannot change deployment selection.
6. Production dependency graph excludes test-only fixtures.
7. Native and unsafe dependency boundaries are inventoried and reviewed.
8. Lockfile and feature-specific SBOM are reproducible and verified.
9. Supported offline builds require no undeclared network dependency.
10. Workspace consumer and migration compatibility evidence precedes feature-default changes.
