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
