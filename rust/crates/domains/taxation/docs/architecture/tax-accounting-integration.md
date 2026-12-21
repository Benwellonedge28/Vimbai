# tax accounting integration

**Proposed / NotRun.** [Named master path, line 3424](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3424); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Provide qualified determination reference only to Accounting, which governs recognition.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Same determination replay cannot create another accepted posting.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns tax interpretation and ledger handoff.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/accounting.rs:440` (`pub fn summary_report<G: Graph + ?Sized>(`): Tax accounting summary has its own domain report entrypoint, distinct from ledger-owned records.

Revision 60 source observation at 2187ba166dcc (blob 8cb9f31c0651391f3621cc5b3d2068a70fcdb27b): The pinned architecture names tax-accounting-integration within Taxation.

Proposed qualified behavior: Supply qualified determination and original intent; precondition approved period, reconcile posted Ledger receipt separately and preserve historical amounts.

Revision 48 source observation at 2187ba166dcc (blob 8cb9f31c0651391f3621cc5b3d2068a70fcdb27b): Tax Accounting integration is an existing boundary document.
Proposed protected behavior: Taxation qualifies rules, Accounting recognizes financial meaning, and a durable ledger receipt proves posting separately.

Reconciliation rule: Tax summary references source return edition and observed amounts, while ledger receipt remains independently supplied; computed value alone cannot establish a posting.

# Integration

```text
authorized tax and period evidence
   ↓
tax interpretation and ledger handoff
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

File-specific proposed acceptance (NotRun): Synthetic tax summary T contains amount 10 but no independently supplied journal evidence; retain T as summary, posting unknown.

Proposed acceptance IDs TFX06, TFX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC04, TC06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]