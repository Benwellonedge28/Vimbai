# open item model

**Proposed / NotRun.** [Named master path, line 3034](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3034); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Calculate residual from accepted origin, effective credits and qualified allocations by cut.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

100 less accepted 30 equals 70; pending 20 remains separate.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns amount owed by supplier account cut.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:217` (`pub fn creditor_account(`): The ledger exposes a creditor-specific history and balance projection.

Revision 57 source observation at 2187ba166dcc (blob c1a7a0e3f19037f0dee13283a7541ba50724555f): Open item has its own design.
Proposed qualified behavior: Remain due until an approved application or legal/accounting adjustment; show unapplied outflows separately in cut-qualified projections.

Reconciliation rule: Retain open item identity and independent closure observation with its due cutoff; zero net balance alone cannot establish closure of each item.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
amount owed by supplier account cut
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

File-specific proposed acceptance (NotRun): Provide creditor items O1 and O2 with cancelling signed observations and no closure links; preserve both item records and an unresolved item-level closure qualification.

Proposed acceptance IDs IRX02, IRX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]