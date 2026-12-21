# ledger reconciliation

**Proposed / NotRun.** [Named master path, line 3425](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3425); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Compare typed assessed and recorded amounts at qualified cuts, retaining discrepancies.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Equal totals lacking original journal reference do not reconcile.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns tax-to-accounting cut reconciliation.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/accounting.rs:440` (`pub fn summary_report<G: Graph + ?Sized>(`): Tax accounting provides a separately named summary report boundary over recorded domain data.

Revision 60 source observation at 2187ba166dcc (blob f569764118c6827092c1d553d3f8ca4fd0dd20a2): The pinned architecture names ledger-reconciliation within Taxation.

Proposed qualified behavior: Reconcile source obligation and exact typed Ledger receipts on comparable periods; distinguish paid, assessed and posted, and incomplete control cuts.

Revision 48 source observation at 2187ba166dcc (blob f569764118c6827092c1d553d3f8ca4fd0dd20a2): Dedicated design describes reconciliation across authoritative owners.
Proposed protected behavior: Compare exact lines and source coverage per tax and period, not merely totals; preserve unmatched items.

Reconciliation rule: Maintain independent tax observation record, local report and ledger-owned durable posting reference as different evidence categories.

# Integration

```text
authorized tax and period evidence
   ↓
tax-to-accounting cut reconciliation
   ↓
qualified tax, compliance and accounting consumers
```

# Scalability

No semantic limit is imposed on eligible obligations, filings or exact amounts. Apply explicit bounded work budgets.

# Determinism

Freeze policy, source cut and exact ordering.

# Resource safety

Use bounded Safe Rust; never hold store locks during external I/O.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

# Testing

File-specific proposed acceptance (NotRun): Synthetic tax report T lists amount and no ledger receipt; report T as summary and posting unresolved.

Proposed acceptance IDs TFX06, TFX08, TFX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC06, TC09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]