# control account reconciliation

**Batch 073 implementation handoff reconciliation.** Use posted, scoped evidence and same-cut balances when bridging aging and general ledger; don't double-subtract allowance already used. See [operation contracts](../../../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Proposed / NotRun.** [Named master path, line 3345](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L3345); pinned Git blob eb4f0caa874204c02107e1d60c26ed81f15d1dd4. [Reconciled owner design](../../RECEIVABLES-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Compare complete AR scope with authoritative control at same cut and currency.

## Ownership and preservation

AR manages scoped obligations and applications, not financial settlement authority or outbound transfer. Preserve debtor/source identity, due terms, residual and acknowledged operations. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Equal totals with missing equal debit/credit are not reconciled.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns subledger/control agreement.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Revision 57 source observation at 2187ba166dcc (blob 6e366436e32f20481a3e6af487c441ad80abefa3): The design treats control reconciliation as independent.
Proposed qualified behavior: Reconcile only matching source cut/currency/period and enumerate open differences; equal totals without lineage and full coverage are not proof.

Observed pinned source `rust/crates/domains/receivables/src/sales_ledger.rs:207` (`let reconciled = difference.to_f64_lossy() < 0.01;`): Current reconciliation uses a lossy converted difference and threshold.

Reconciliation rule: Record legacy comparison and independently qualified exact amount and identity coverage as separate fields.

# Integration

```text
authorized document, obligation or external payment evidence
   ↓
subledger/control agreement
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

File-specific proposed acceptance (NotRun): Use two equal synthetic totals with one differing debtor item ID; qualified reconciliation remains open despite legacy numeric agreement.

Proposed acceptance IDs IRX10, IRX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
