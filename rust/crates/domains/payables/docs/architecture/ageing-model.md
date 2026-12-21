# ageing model

**Proposed / NotRun.** [Named master path, line 3041](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3041); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Bucket open obligations using named date basis, currency and scope completeness.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Missing due date is unclassified, not current; currencies remain distinct.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns Payables as-of windows and completeness.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:754` (`pub fn due_plan(rows: &[Value], today: &str) -> Value {`): The due-plan calculation accepts record rows plus a date argument.

Revision 57 source observation at 2187ba166dcc (blob bfc16dbde61669c38630be9b8190bb66c4e89d70): Payables has a separate ageing model.
Proposed qualified behavior: Use approved due schedule at explicit fiscal date and recognition cut, show credits/disputes distinct, and no complete total on missing pages.

Reconciliation rule: Preserve explicit reporting date and due-date basis alongside aging bucket membership, marking missing dates unknown rather than assigning a bucket by current clock.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
Payables as-of windows and completeness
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

File-specific proposed acceptance (NotRun): Provide two mock obligation records both valued 50, one with known due date and one missing due date; report dated bucket and unknown entry separately.

Proposed acceptance IDs IRX10, IRX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]