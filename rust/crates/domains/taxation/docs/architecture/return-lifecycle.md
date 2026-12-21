# return lifecycle

**Proposed / NotRun.** [Named master path, line 3428](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3428); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Freeze facts for prepared and reviewed state; separate submitted, accepted and unresolved.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Revised facts invalidate review; previous receipt cannot prove new version.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns tax return data editions.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 7597766a45e7bd9694f6e7dd41e52c5fffb93d35): The pinned architecture names return-lifecycle within Taxation.

Proposed qualified behavior: Bind exact entity/period/taxonomy to draft, approved, submitted and accepted; prior version superseded only with legitimate successor evidence.

Revision 48 source observation at 2187ba166dcc (blob 7597766a45e7bd9694f6e7dd41e52c5fffb93d35): Return lifecycle design is separate from filing design.
Proposed protected behavior: Freeze population and ledger cut; issued editions immutable, corrections link old and new, not update in place.

Observed pinned source `rust/crates/domains/taxation/src/accounting.rs:337` (`pub fn list_returns<G: Graph + ?Sized>(`): Return listing uses recorded type, jurisdiction, status and period filters.

Reconciliation rule: Preserve each return edition and status evidence source; a stored status is not independent verification of filing receipt.

# Integration

```text
authorized tax and period evidence
   ↓
tax return data editions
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

File-specific proposed acceptance (NotRun): Synthetic return R has status label submitted but lacks external receipt; display label and unresolved acceptance separately.

Proposed acceptance IDs TFX04, TFX06, TFX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC03, TC07, TC09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
