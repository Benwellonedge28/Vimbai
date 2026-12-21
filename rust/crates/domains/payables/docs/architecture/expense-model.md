# expense model

**Batch 062 implementation handoff reconciliation.** Use a scoped draft and explicit owner handoff; original receipt, corrected typed facts and approved claim remain separate. See [operation contracts](../../../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Proposed / NotRun.** [Named master path, line 3037](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3037); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Capture permitted expense classification candidate, receipt and exact claimant amount separately from recognition.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Missing original or wrong claimant prevents qualified liability adoption.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns expense claim and reimbursement effects.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 57 source observation at 2187ba166dcc (blob 83820d722f4a84e97e05dbeff186606377c94a4c): The design distinguishes claims within Payables.
Proposed qualified behavior: Freeze approval exact amount per revision; reimbursements have independent payment proof and matching application; neither claimant submission nor approval is paid.

Observed pinned source `rust/crates/domains/payables/src/expenses.rs:88` (`fields.insert("status".into(), json!(PENDING));`): New expense claims begin with a pending status in the expense service.

Reconciliation rule: A submitted claim records expense ID and claim edition independently from review disposition and any accounting evidence.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
expense claim and reimbursement effects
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

File-specific proposed acceptance (NotRun): Submit claim E1 with missing supporting observation; preserve pending claim and no independent approval or posting record.

Proposed acceptance IDs IRX02, IRX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
