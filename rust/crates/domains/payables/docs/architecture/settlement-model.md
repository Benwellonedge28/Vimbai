# settlement model

**Proposed / NotRun.** [Named master path, line 3039](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3039); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Separate payment observation, operational application and journal effect.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Genuine transfer of 20 with wrong Book proof cannot settle target obligation.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns supplier payout evidence and payment application.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:217` (`pub fn creditor_account(`): The creditor-account read operation exposes operational history rather than external settlement evidence.

Revision 57 source observation at 2187ba166dcc (blob e2421ad024d6395482af9e7e76084b3f23a0d61b): Settlement is separate from payment planning.
Proposed qualified behavior: Record independently sourced debit, receipt identity and applied amount; classify expected, observed, verified, applied and posted separately.

Reconciliation rule: Preserve observed payment record and its linked obligation identity separately from independently confirmed settlement qualification; equal amount is insufficient.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
supplier payout evidence and payment application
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

File-specific proposed acceptance (NotRun): Given synthetic creditor account with a payment label and no independent settlement reference, display label and settlement unresolved while retaining original obligation ID.

Proposed acceptance IDs IRX02, IRX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]