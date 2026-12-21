# File companion: Cargo.toml

**Exact source:** [rust/crates/domains/security/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/Cargo.toml)

**Git blob:** `a86d8cb71ae35128d0452d4dc18363b3faf8df6e` · 620 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/Cargo.toml:2](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/Cargo.toml#L2).

Observed source: The pinned Cargo manifest declares the Security package identity. Presence of a package name alone gives no runtime policy or feature-qualification evidence.

Required boundary: Build evidence binds the exact package identity, pinned input and observed build status; publishing metadata does not imply approved policy, verified security or accepted operation.

**File-specific proposed acceptance (NotRun):** A fictional build record names vimbai_service_security but no execution result. Report BuildNotRun and no qualification; an identically labelled report for another pin is separate.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/domains/security/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

## Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/Cargo.toml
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

## F1072 · rust/crates/domains/security/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml.md)

Source Git blob: a86d8cb71ae35128d0452d4dc18363b3faf8df6e. Companion SHA-256: fb0ad8b9e634155e019cc0a2f339a0a302c26e955ec20f7731b9eef6dc236fba.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: configuration or data. Static source verified; runtime NotRun.

#### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml#L9)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
