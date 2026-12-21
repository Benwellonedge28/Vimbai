# File companion: Cargo.toml

**Exact source:** [rust/crates/platform/tenancy/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/Cargo.toml)

**Git blob:** `be730440536faee0bd326e32a19a03f84836ae36` · 538 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/platform/tenancy/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/Cargo.toml#L12). The active manifest declares the offline-sync package by its relative sibling path.

Reconciliation rule: Document this actual declared dependency independently from future tenancy design modules; a descriptive package name alone does not prove that a new dependency is present.

File-specific proposed acceptance (NotRun): Parse the isolated pinned manifest and confirm exact declared path ../offline-sync; dependency report remains unchanged if future design documentation labels are added.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns the declared keys and data shape of the configuration artifact in [`rust/crates/platform/tenancy/Cargo.toml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/Cargo.toml). Start at the pinned review anchor **package**, line 1; an anchor is not a verified runtime effect.

## Does not own

This file does not own business interpretation, provider capabilities, or the code that executes the configuration.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: ADR-010 and single-writer handoff govern; no attached-Book fallback, ordinary detach or restored writer authority.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/tenancy/Cargo.toml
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

## F1690 · rust/crates/platform/tenancy/Cargo.toml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/Cargo.toml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/Cargo.toml.md)

Source Git blob: be730440536faee0bd326e32a19a03f84836ae36. Companion SHA-256: 00b380a52b39bfcd17deff77c72a2718fd4331cd285c696472bc33372e471674.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/Cargo.toml): vimbai_tenancy. Review type: configuration or data. Static source verified; runtime NotRun.

#### Review anchors

- [package, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/Cargo.toml#L1)
- [dependencies, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/tenancy/Cargo.toml#L9)

#### Implementation boundary

**Preserve:** ADR-010 and single-writer handoff govern; no attached-Book fallback, ordinary detach or restored writer authority.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
