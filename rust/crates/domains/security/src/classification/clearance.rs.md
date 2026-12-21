# clearance.rs design contract

**Contract:** TRUST6-058 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/classification/clearance.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Represent held classification under purpose/scope and observed revision; compare under current admission rules without converting lexical order into rank.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ClearanceNotQualified cannot grant effect admission. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-058-A1

Equal display label with different approved scope supplies no cross-scope dominance. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 115 readiness rider: Validate payroll disclosure labels under current register

[Review scope](../../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `bd69ffe46811053485411e6f431c84b9167c4055`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security classification authority

**Typed input and preconditions:** Pinned validates Clearance against configured registry; inputs classification version and intended payroll output purpose..

**Required result:** Qualification requires registry validation and current action-specific scoped policy; aggregate and employee-detail outputs consume different approved disclosure rules.

**Failure/no-effect boundary:** A constructed clearance never acts as current payroll grant or sharing consent.

**Acceptance cases (NotRun):**

- B115-07-A: Supported label validates, but nonauthorized reviewer still receives no individual payslip.
- B115-07-B: Removed/unknown classification fails typed payroll disclosure rather than falling back to broad visibility.


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/classification/clearance.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/classification/clearance.rs). Start at the pinned review anchor **struct Clearance**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Observed pinned source `rust/crates/domains/security/src/classification/clearance.rs:8` (`pub struct Clearance(Classification);`): Clearance wraps the existing classification record as its own type.

Reconciliation rule: Keep clearance metadata type distinct from an access decision; a classification descriptor cannot be treated as a permission receipt.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/classification/clearance.rs
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic subject has a recorded clearance descriptor and no decision evidence; administrative display reports descriptor present and permission unresolved.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F1124 · rust/crates/domains/security/src/classification/clearance.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/classification/clearance.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/classification/clearance.rs.md)

Source Git blob: bd69ffe46811053485411e6f431c84b9167c4055. Companion SHA-256: 85902d6ebc6c03b2e55b007660e36733c63b2e060e4b6d4b98148f4ef1a24f68.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Clearance, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/classification/clearance.rs#L8)
- [fn new, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/classification/clearance.rs#L11)
- [fn classification, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/classification/clearance.rs#L19)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
