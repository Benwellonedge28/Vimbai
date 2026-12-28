# File companion: Cargo.toml

**Exact source:** [rust/crates/common/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/Cargo.toml)

**Git blob:** `e18af7884027933ae32f74721af173324037c3f8` · 314 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/common/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Observed pinned source `rust/crates/common/Cargo.toml:2` (`name = "vimbai_common"`): The Common package manifest declares its own package identity independently from downstream domain dependencies.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep shared primitive owner package distinct from consumer-specific domain contracts and record declared package identity independently of tested primitive behavior.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/common/Cargo.toml
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Pin normalized configuration bytes and precedence; no guess on unknown required keys.

# Resource safety

Bound bounded validation before allocating or provisioning; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Preserve native format, comparison rules and approved schema/version. Do not persist secret values in the design.

# Testing

File-specific proposed acceptance (NotRun): Inspect mock workspace package list with Common and a consumer; graph shows shared owner identity and no implied verification of a consumer-specific calculation.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0860 · rust/crates/common/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml.md)

Source Git blob: e18af7884027933ae32f74721af173324037c3f8. Companion SHA-256: 12319287e8a3948953b8f7aa0fb3e8de4b79543af882d8afb0f604dd2b0af846.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml): vimbai_common. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml#L9)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Cargo.toml — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Cargo.toml — implementation contract

Status: D2 candidate; unclaimed local design, not frozen.
Source: `rust/crates/common/Cargo.toml`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `e18af7884027933ae32f74721af173324037c3f8`. Complete source inspected. Proposed interfaces below are not existing APIs.

### Authority and observed manifest
Package vimbai_common inherits version, edition, license and authors from workspace. Direct dependencies serde, serde_json and bigdecimal all inherit workspace settings. Actual resolved versions, features, MSRV and transitive code are not established by this file alone.

### Proposed dependency contract
Preserve package identity and workspace inheritance. Common owns pure financial primitives and shared vocabulary; do not introduce database, HTTP, runtime or service dependencies. Review workspace Cargo.toml, Cargo.lock and feature graph before adding entropy or digest implementation dependencies. Prefer reviewed Safe Rust dependencies; verify native/unsafe transitive boundaries rather than assuming forbid(unsafe_code) proves entire graph safe. Exact decimal ingestion must preserve lexical precision: audit serde_json arbitrary_precision feature and all Value construction paths before enabling workspace-wide changes. Bigdecimal division behavior, scale representation and resource costs require pinned-version tests. If feature changes alter wire behavior, publish versioned migration and test all consumers. No unconditional network features. Test-only dependencies isolated from production.

### Build, security and recovery
Reproducible locked builds, dependency provenance, license review, SBOM, advisory review and platform matrix. Offline build uses verified cached sources; missing dependencies fail explicitly. Record resolved graph and toolchain digest in release evidence. Feature combinations must not change accounting semantics or enable test entropy in production. Rollback preserves readable financial records and historical digests. D4 requires workspace and consumer evidence; no manifest changes authorized by this local design.

### Acceptance criteria
1. Workspace inherited metadata resolves consistently.
2. Locked dependency graph is reproducible.
3. Common has no reverse service dependency.
4. Exact JSON decimal round-trip tested across supported features.
5. Dependency safety and native boundaries documented.
6. Offline locked build succeeds with verified cache.
7. Production excludes test entropy providers.
8. Feature matrix preserves financial semantics.
9. SBOM and license evidence matches resolved graph.
10. Upgrade and rollback preserve canonical wire compatibility.
