# File companion: Cargo.toml

**Exact source:** [rust/crates/adapters/gateway/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/gateway/Cargo.toml)

**Git blob:** `102eca92ccae6d9e118f2f98cac9bc05eed0f414` · 476 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/adapters/gateway/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Observed pinned source `rust/crates/adapters/gateway/Cargo.toml:13` (`sso = { package = "vimbai_sso", path = "../../platform/identity" }`): Gateway manifest references the existing Identity package as an explicitly named dependency.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

Reconciliation rule: Keep administrative route diagnostics independent of Identity record ownership, avoiding duplicate authoritative identity data in the adapter.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/adapters/gateway/Cargo.toml
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Pin normalized configuration bytes and precedence; no guess on unknown required keys.

# Resource safety

Bound bounded validation before allocating or provisioning; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Preserve native format, comparison rules and approved schema/version. Do not persist secret values in the design.

# Testing

File-specific proposed acceptance (NotRun): Synthetic manifest introduces a second identity record owner; review flags competing authority without creating a new account or granting permission.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0650 · rust/crates/adapters/gateway/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml.md)

Source Git blob: 102eca92ccae6d9e118f2f98cac9bc05eed0f414. Companion SHA-256: 3e22def21137851ea56a130e2eadbb6987d59c94d12ddb0d35cb3c6a41e536ea.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml): vimbai_gateway. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml#L9)

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Rust gateway package dependency boundary

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Rust gateway package dependency boundary

### 14.1 Document identity

**Work package** Rust gateway package dependency boundary · P1, P2 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/gateway/Cargo.toml` · **Design path** `rust/crates/adapters/gateway/Cargo.toml.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `102eca92ccae6d9e118f2f98cac9bc05eed0f414` · **Review** Manifest read completely. Direct relationship verified against workspace manifest/lock evidence.

**Authority and responsible component** Workspace owns dependency and toolchain policy. The named crate owns this manifest.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Declare package vimbai_gateway and its first-party supported workspace composition.

### 14.3 Existing implementation

Axum with ws, chrono, serde_json preserve_order, identity aliased as sso, and tower util.

### 14.4 Architectural design

Keep workspace ownership and one supported dependency direction. Treat every change to dependencies or feature sets as its own reviewed graph change.

### 14.5 Directory and file structure

The pinned package manifest declares direct requirements. Workspace manifest and lockfile record resolution and shared policy. Component source docs own the code behavior.

### 14.6 File-level specifications

No runtime API is introduced by the manifest. Keep package identity and existing features while changing only declarations required by approved source contracts.

### 14.7 Behavioural contracts

Cargo uses the workspace lockfile for pinned resolution. Qualify dependencies and per-feature behavior before distributing builds. Do not turn optional infrastructure into a mandatory package requirement.

### 14.8 Data contracts

Package identity and feature declarations are versioned build metadata. Data or protocol shape remains in the owner specification.

### 14.9 Financial invariants

Build composition does not implement monetary semantics. Required scope and financial contracts are tested independently.

### 14.10 Error handling

Fail the build for missing locked resolution or forbidden dependency direction. Diagnose with package, alias and active profile, excluding private credentials.

### 14.11 Integration

Direct consumers are local-runtime and sync-server. The path table is compiled from the Go route manifest. Do not create a gateway → API dependency as both applications compose them.

### 14.12 Migration

No deployment data migration for the manifest. Lock changes require reviewed updates, compatible features and consumer rebuilds.

### 14.13 Security and privacy

Retain Safe Rust first-party policy and audit unsafe or native third-party code according to workspace supply chain rules.

### 14.14 Resource management

Avoid enabling unnecessary feature sets. Record feature closure and its build and runtime impact.

### 14.15 Implementation sequence

For the isolated route-table implementation, declare serde = { workspace = true } to derive duplicate-field-checking decoders. Serde is already resolved in the workspace lock; update the package dependency edge with Cargo and run the locked gateway build. Other changes depend on integration.

### 14.16 Verification

Plan workspace locked metadata, dependency boundary gate and consumer build coverage against declared target features.

### 14.17 Acceptance criteria

D4 requires final underlying source integrations and verified feature/dependency closure. Accept changed manifest only with tested consumer graph and documented provenance.

### 14.18 Outstanding decisions

Runtime and build verification are pending. No source/manifest edits or freeze.
