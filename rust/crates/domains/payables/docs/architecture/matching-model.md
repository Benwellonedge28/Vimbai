# matching model

**Proposed / NotRun.** [Named master path, line 3036](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3036); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Compare procurement, receipt and invoice line identities under pinned rule and tolerance.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Ordered 10, received 8, invoiced 10: 2 unmatched and no settlement authority.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns purchase bill match eligibility.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:305` (`pub fn purchases_reconcile(`): The purchases ledger reconciliation function reports aggregate comparison independently from item-origin matching.

Revision 57 source observation at 2187ba166dcc (blob d7ea0baa00457e983a71a898648bbd38b3f0fe5d): The design separates matching, obligation and settlement.
Proposed qualified behavior: Compare scoped ordered, accepted and billed line IDs with exact quantities/rates; partial match preserves unresolved remainder and no auto-payment.

Reconciliation rule: Record invoice, receipt and obligation candidate IDs independently and retain missing item evidence despite matching aggregate values.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
purchase bill match eligibility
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

File-specific proposed acceptance (NotRun): Mock two invoice candidates each 10 for different supplier record identities, with receipt reference for only one; match candidate remains unresolved for the other.

Proposed acceptance IDs IRX05, IRX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]