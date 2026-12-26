# File companion: Cargo.toml

**Exact source:** [rust/crates/platform/identity/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/Cargo.toml)

**Git blob:** `028e494cc1fdb6e322430bf8fe475e7df7eeee55` · 744 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/platform/identity/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/Cargo.toml#L2). The package identifier currently differs from its enclosing platform directory name.

Reconciliation rule: Preserve the actual Cargo package name in documentation and dependency metadata; an Identity design label is not proof that an independently named package exists or is active.

File-specific proposed acceptance (NotRun): Read the isolated pinned manifest; expected extracted package vimbai_sso, not identity, and no Cargo or runtime state mutation.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/platform/identity/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

## Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/Cargo.toml
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Pin normalized configuration bytes and precedence; no guess on unknown required keys.

## Resource safety

Bound bounded validation before allocating or provisioning; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Preserve native format, comparison rules and approved schema/version. Do not persist secret values in the design.

## Testing

Validate syntax plus one unsupported version or missing required value without applying a partial change. Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1658 · rust/crates/platform/identity/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml.md)

Source Git blob: 028e494cc1fdb6e322430bf8fe475e7df7eeee55. Companion SHA-256: ccea5b0f50162c7267edd36d7a58837ac30112d751763e8479cb32142bd446f4.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: configuration or data. Static source verified; runtime NotRun.

#### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml#L1)
- [dependencies, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml#L8)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Identity crate dependency contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Identity crate dependency contract
Status: D1 candidate; target D4. Source blob 028e494cc1fdb6e322430bf8fe475e7df7eeee55.
Existing package vimbai_sso 0.2.0, Rust 2021. Direct local dependencies vimbai_common and vimbai_store. External dependencies: base64, chrono (std/clock), hmac, indexmap, p256 (ecdsa), quick-xml, rsa (sha2), serde (derive), serde_json, sha2, sha1, getrandom, subtle, bcrypt, unicode-normalization.

Preserve package identity and workspace resolution until migration is approved. Own dependency declaration only; cryptographic policy belongs to crypto specification. Keep forbid(unsafe_code) for first-party Rust; audit transitive unsafe and platform boundaries separately. Do not remove chrono clock or getrandom until actual consumers are inspected; isolate entropy and clock acquisition at trusted runtime adapters. SHA-1 use must be audited for legacy interoperability, not approved for new signatures. Lockfile, feature graph, target builds, licensing and vulnerability evidence must be verified before D4. No new dependency without necessity, ownership, version compatibility and supply-chain review. Offline build requires verified vendored/cache artifacts; missing dependencies fail explicitly. No central runtime service required by manifest.

Acceptance: M1 locked workspace metadata resolves; M2 feature graph recorded per target; M3 no unauthorized dependency additions; M4 reproducible offline build with verified artifacts; M5 security advisory review and unsafe boundary inventory; M6 all crypto algorithm consumers mapped. These checks remain unexecuted; no dependency changes made.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/Cargo.toml.md`. This compatibility pointer defines no requirements.
