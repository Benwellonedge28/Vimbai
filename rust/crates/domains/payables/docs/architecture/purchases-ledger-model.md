# purchases ledger model

**Batch 064 implementation handoff reconciliation.** Do not admit a second payable from a cost allocation or from a corrected invoice replay; qualify the AP obligation separately. See [operation contracts](../../../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Proposed / NotRun.** [Named master path, line 3033](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3033); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Project verified obligations and effects through scoped exact cut and coverage into read-only history.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Matching debit/credit totals are insufficient when source identity is missing.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns Payables accounting view.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 57 source observation at 2187ba166dcc (blob a9e9ccfae9eaec9d9e7f908bac387f193b0d7257): The design separates purchases ledger from source record intake.
Proposed qualified behavior: Use scoped authoritative posting references and exact per-currency sums; legacy neutral movements stay visible but don't authorize changes.

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:217` (`pub fn creditor_account(`): The purchases ledger exposes a creditor-specific account projection.

Reconciliation rule: Record each operational item identity and date independently of derived running balance, anchoring the requested observation cut.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
Payables accounting view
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

File-specific proposed acceptance (NotRun): Read synthetic transactions T1 and T2 with cancelling balances; expect both chronology entries retained even where closing total equals zero.

Proposed acceptance IDs IRX05, IRX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
