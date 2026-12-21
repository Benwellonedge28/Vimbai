# reconciliation model

**Proposed / NotRun.** [Named master path, line 3042](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3042); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Compare same-cut creditor statements with exact obligation, origin and allocations.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Equal amounts from different creditors are not a match.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns matched obligation and external debit evidence.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 57 source observation at 2187ba166dcc (blob cfbf6e89b518b571fcc84e480ca1caf51e7945a1): Reconciliation has a dedicated architecture document.
Proposed qualified behavior: Require complete Bill cut, approved allocations and independent bank proof; amount equality and locally approved status do not qualify.

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:318` (`let reconciled = difference.to_f64_lossy() < 0.01;`): Current reconciliation compares lossy converted amount difference to a fixed threshold.

Reconciliation rule: Keep the baseline result separate from qualified exact reconciliation, which requires explicit greatest allowed difference policy and source identities.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
matched obligation and external debit evidence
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

File-specific proposed acceptance (NotRun): Use equal closing amounts from different synthetic transaction identities; legacy summary can match while qualified reconciliation remains incomplete.

Proposed acceptance IDs IRX08, IRX10, IRX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
