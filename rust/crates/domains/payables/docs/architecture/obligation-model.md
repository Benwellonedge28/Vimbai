# obligation model

**Proposed / NotRun.** [Named master path, line 3032](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3032); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Capture immutable source revision, exact amount, currency, due terms and creditor with versioned state.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Stale amendment cannot replace accepted original or retroactively change settlement evidence.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns supplier obligation identities and version.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:217` (`pub fn creditor_account(`): The creditor account operation returns owner-held operational history separately from control summary.

Revision 57 source observation at 2187ba166dcc (blob edac9b31cc236dc97ed37d63db0639e8abedd15d): The design treats obligation separately from expense and intake.
Proposed qualified behavior: Open only from qualified recognition decision; preserve dispute/hold as separate metadata, relate later adjustments to immutable original.

Reconciliation rule: Keep obligation item identity, exact amount and observed creditor reference separately from net balance and closure notes.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
supplier obligation identities and version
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

File-specific proposed acceptance (NotRun): Read a mock creditor account with two obligation candidates of equal amount and distinct document references; retain both and unresolved closure when no observed closure references exist.

Proposed acceptance IDs IRX05, IRX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]