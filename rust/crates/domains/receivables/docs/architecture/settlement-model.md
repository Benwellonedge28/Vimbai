# settlement model

**Proposed / NotRun.** [Named master path, line 3335](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3335); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Bind remittance and qualified owner proof to original scope, exact amount and time.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Payment from wrong debtor cannot settle same-amount obligation.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns matched external receipts and open-item state.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/receivables/src/bad_debts.rs:139` (`pub fn recovery_summary(`): The bad-debt owner supplies a recovery summary independently of sales ledger obligations.

Revision 57 source observation at 2187ba166dcc (blob 4200a6b5172d50c02f1f6f8d274045d9527586cb): Receivables defines settlement as a distinct model.
Proposed qualified behavior: Settlement and application receipts may arrive out of order; use stable scoped linkage and both owner proofs before fully applied status.

Reconciliation rule: Retain recovery summary observation separately from individual application evidence and independent external settlement; aggregate recovery cannot qualify matched item identity.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
matched external receipts and open-item state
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

File-specific proposed acceptance (NotRun): A mock recovery summary 20 without supporting application reference remains an observed summary, with no claim of verified settlement or obligation closure.

Proposed acceptance IDs IRX02, IRX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]