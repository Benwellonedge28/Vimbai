# assessment lifecycle

**Proposed / NotRun.** [Named master path, line 3426](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3426); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Freeze assessment and supportive determination at each proposed, accepted or superseded transition.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Original accepted amount cannot be overwritten by reopen action.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns external assessment and response.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/accounting.rs:337` (`pub fn list_returns<G: Graph + ?Sized>(`): Return listing reads recorded type, period, jurisdiction and status rather than external authority outcome.

Revision 60 source observation at 2187ba166dcc (blob 2e19e1d5ab47be3b07a2fe26a62e85fa4ae6f70d): The pinned architecture names assessment-lifecycle within Taxation.

Proposed qualified behavior: Separate estimate, authorized assessment and amendment; preserve previous periods and link source policy/date and actor authority.

Revision 48 source observation at 2187ba166dcc (blob 2e19e1d5ab47be3b07a2fe26a62e85fa4ae6f70d): Assessment lifecycle is modeled separately from returns.
Proposed protected behavior: Do not overwrite self-assessed figure from an unsigned observation; new qualified assessment references prior cut and reason.

Reconciliation rule: Keep local assessment and return record identity and edition separate from independently received authority notices; recorded status does not establish verified acceptance.

# Integration

```text
authorized tax and period evidence
   ↓
external assessment and response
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

File-specific proposed acceptance (NotRun): Synthetic return R has local reviewed label, but assessment notice absent; display R and unknown external assessment status.

Proposed acceptance IDs TFX01, TFX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC03, TC07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]