# accounting integration

**Proposed / NotRun.** [Named master path, line 3043](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md#L3043); pinned Git blob 7a5a01fa6afa5214c7ad22f6de4d6d8ed6fffdf1. [Reconciled owner design](../../PAYABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Send prequalified typed evidence to Accounting; only owner-qualified Ledger effects may be linked as posted.

## Ownership and preservation

AP operational reconciliation stays distinct from bank/payment observations, Accounting and durable Ledger posting. Keep original obligation, settlement and evidence identities. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/PAYABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Accepted expense draft is not posting; missing receipt remains unresolved.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns bridge from obligations to Accounting.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/payables/src/purchases_ledger.rs:107` (`pub fn purchases_control_summary(`): The purchases ledger summary operation supplies a control balance projection separately from other owners.

Revision 57 source observation at 2187ba166dcc (blob f8855489ecb84db9e9765e4a1e219373148ed2ef): Payables design names a dedicated Accounting integration.
Proposed qualified behavior: Hand off matching basis and invoice revisions, not an inferred payment; only Ledger receipt advances posting projection.

Reconciliation rule: Keep control summary observation and independently observed accounting reference with precise source cut and currency rather than treating aggregate as a posted result.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
bridge from obligations to Accounting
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

File-specific proposed acceptance (NotRun): A mock payable control of 50 and unrelated account summary of 50 with different source identities remain distinct, with reconciliation unresolved.

Proposed acceptance IDs IRX02, IRX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]