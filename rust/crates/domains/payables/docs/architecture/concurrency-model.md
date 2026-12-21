# concurrency model

**Proposed / NotRun.** [Named master path, line 3046](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3046); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Fence adoption with expected obligation revision and publish allocation atomically.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Two allocations of 20 against remaining 20 cannot both apply.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns payable application writer fences.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/expenses.rs:124` (`pub fn list_expense_claims(`): The expense owner supplies collection reads separately from expense claim mutations.

Revision 57 source observation at 2187ba166dcc (blob 890be928b0349f1213883ccc8bcb870bef3a9591): The design describes concurrent operations separately.
Proposed qualified behavior: Use deterministic ordering and atomic expected revisions across receipt and obligation; reconcile unknown by original key.

Reconciliation rule: A review snapshot must retain exact claim revision and cutoff; a later concurrent note update cannot change the older displayed edition.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
payable application writer fences
   ↓
qualified issuing, application and reporting consumers
```

# Scalability

No semantic limit is imposed on qualified documents, evidence items or historical revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Load mock list cut C1 with claim revision one, then another caller changes note to revision two; keep prior read C1 stable or explicitly refresh to a new cut.

Proposed acceptance IDs IRX03, IRX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]