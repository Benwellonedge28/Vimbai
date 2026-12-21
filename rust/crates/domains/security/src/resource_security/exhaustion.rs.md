# exhaustion.rs design contract

**Contract:** TRUST6-096 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/resource_security/exhaustion.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Classify retryable budget deferral versus terminal request shape refusal and preserve prior verified state. Never promote skipped check to pass.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ResourceBudgetExhausted requires explicit outcome without proof fabrication. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-096-A1

Expensive validation stops midway; no permit and retry preserves original identity where relevant. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/domains/security/src/resource_security/exhaustion.rs](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/resource_security/exhaustion.rs#L1). The pinned diagnostic preserves an explicit simulation-budget failure; a protective result is not established here, and the proposed authority contract remains unresolved.

Reconciliation rule: A budget-limited simulation must retain the incomplete status independently of its partial observations; it cannot be relabelled as a verified positive or negative authority outcome.

File-specific proposed acceptance (NotRun): One mock simulation has a complete result descriptor, another has an exhausted-budget descriptor and earlier partial observations. Keep their statuses distinct, with no real access or owner effect.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/resource_security/exhaustion.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/resource_security/exhaustion.rs). Start at the pinned review anchor **fn policy_budget_exhausted**, line 5; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/resource_security/exhaustion.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1482 · rust/crates/domains/security/src/resource_security/exhaustion.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/resource_security/exhaustion.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/resource_security/exhaustion.rs.md)

Source Git blob: 3890a73d41aed44abd8e32569447c075017e9c8a. Companion SHA-256: 3775e495bd7624a860533eb0b9ae94eefb10dcef2f131d51711b57c02307985b.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn policy_budget_exhausted, L5](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/resource_security/exhaustion.rs#L5)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
