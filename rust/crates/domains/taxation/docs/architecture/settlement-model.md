# settlement model

**Proposed / NotRun.** [Named master path, line 3430](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3430); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Observe external settlement with verified exact obligation, currency and receipt, no custody.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Wrong denomination or unqualified bank observation cannot mark settled.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns observed tax remittance and application.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/accounting.rs:337` (`pub fn list_returns<G: Graph + ?Sized>(`): Stored return listings support a local recorded status filter independently of external payment receipt evidence.

Revision 60 source observation at 2187ba166dcc (blob ebfb43e0ac03ef3cb7dc5b80e3acbcfe964a4b46): The pinned architecture names settlement-model within Taxation.

Proposed qualified behavior: Read independently verified payments/adjustments, authorize quantified allocation, and never infer acceptance or autonomously move funds.

Revision 48 source observation at 2187ba166dcc (blob ebfb43e0ac03ef3cb7dc5b80e3acbcfe964a4b46): Settlement model sits beside filing and ledger integration.
Proposed protected behavior: Apply exact verified payment to named obligation once; do not infer settlement from filing or local status.

Reconciliation rule: An administrative paid label and independently observed settlement receipt or ledger reference remain separate evidence types in return history.

# Integration

```text
authorized tax and period evidence
   ↓
observed tax remittance and application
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

File-specific proposed acceptance (NotRun): Synthetic return R has recorded paid label with no receipt or ledger reference; preserve label and report settlement evidence unresolved.

Proposed acceptance IDs TFX05, TFX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC05, TC06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]