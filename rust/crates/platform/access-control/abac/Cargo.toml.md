# File companion: Cargo.toml

**Exact source:** [rust/crates/platform/access-control/abac/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/access-control/abac/Cargo.toml)

**Git blob:** `24eac2dd1192c857e01f72afb9086dae96e82880` · 356 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/platform/access-control/abac/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

# Invariants

Observed pinned source `rust/crates/platform/access-control/abac/Cargo.toml:12` (`vimbai_common = { path = "../../../common" }`): Attribute access-control manifest uses the existing Common package dependency for shared primitives.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Administrative metadata schemas should reuse shared primitive definitions rather than creating a competing common record identity implementation inside ABAC.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/access-control/abac/Cargo.toml
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Pin normalized configuration bytes and precedence; no guess on unknown required keys.

# Resource safety

Bound bounded validation before allocating or provisioning; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Preserve native format, comparison rules and approved schema/version. Do not persist secret values in the design.

# Testing

File-specific proposed acceptance (NotRun): Synthetic manifest introduces another shared metadata type owner; design review flags duplicate responsibility without modifying actual permissions.

Validate syntax plus one unsupported version or missing required value without applying a partial change. Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1624 · rust/crates/platform/access-control/abac/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml.md)

Source Git blob: 24eac2dd1192c857e01f72afb9086dae96e82880. Companion SHA-256: 8ebf70a58bff1144f55cff1ab89f486d07e056b20906edefdc8a0c8d5dc3ee8c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml): vimbai_abac. Review type: configuration or data. Static source verified; runtime NotRun.

### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml#L1)
- [dependencies, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/access-control/abac/Cargo.toml#L8)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: ABAC package dependency boundary

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## ABAC package dependency boundary

### 14.1 Document identity

**Work package** ABAC package dependency boundary · P1, P2 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac/Cargo.toml` · **Design path** `rust/crates/platform/access-control/abac/Cargo.toml.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `de68c841c3b878f338d304f3f151b47ef9e12e89` · **Review** Manifest read completely. Direct relationship verified against workspace manifest/lock evidence.

**Authority and responsible component** Workspace owns dependency and toolchain policy. The named crate owns this manifest.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Declare package vimbai_abac and its first-party supported workspace composition.

### 14.3 Existing implementation

Edition 2021 with indexmap, serde derive and serde_json.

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

Exact policy types require reconciliation with common exact money/unit representations. Policy compilation stays independent of API and database handles.

### 14.12 Migration

No deployment data migration for the manifest. Lock changes require reviewed updates, compatible features and consumer rebuilds.

### 14.13 Security and privacy

Retain Safe Rust first-party policy and audit unsafe or native third-party code according to workspace supply chain rules.

### 14.14 Resource management

Avoid enabling unnecessary feature sets. Record feature closure and its build and runtime impact.

### 14.15 Implementation sequence

Keep manifest unchanged through pure snapshot planning. Once exact value integration is specified, use existing common authority rather than a parallel decimal implementation.

### 14.16 Verification

Plan workspace locked metadata, dependency boundary gate and consumer build coverage against declared target features.

### 14.17 Acceptance criteria

D4 requires final underlying source integrations and verified feature/dependency closure. Accept changed manifest only with tested consumer graph and documented provenance.

### 14.18 Outstanding decisions

Runtime and build verification are pending. No source/manifest edits or freeze.
