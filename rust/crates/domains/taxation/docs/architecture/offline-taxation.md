# offline taxation

**Proposed / NotRun.** [Named master path, line 3432](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3432); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Allow only permitted provisional evidence with immutable origin and base revision.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Reconnect with changed rule version triggers review, not restatement.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns offline local drafts and evidence.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/compliance.rs:85` (`pub fn list_obligations<G: Graph + ?Sized>(`): Local obligation retrieval selects stored company records with optional status filter.

Revision 60 source observation at 2187ba166dcc (blob 759fb44b39c06bedcf37d88f113cde779baf7b21): The pinned architecture names offline-taxation within Taxation.

Proposed qualified behavior: Use signed cached rule only for permitted classification and valid cut; draft is not filed, and refresh current authority before publishing.

Revision 48 source observation at 2187ba166dcc (blob 759fb44b39c06bedcf37d88f113cde779baf7b21): Offline behavior is separately documented.
Proposed protected behavior: Offline entry may preserve a draft and its rule evidence but must recheck current scope and eligibility before real submission.

Reconciliation rule: Offline obligation snapshot retains source inventory edition and local observation state; an empty page cannot establish absence of actual obligations or external acceptance.

# Integration

```text
authorized tax and period evidence
   ↓
offline local drafts and evidence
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

File-specific proposed acceptance (NotRun): Synthetic offline obligation list is empty with unknown source completeness; display incomplete coverage rather than confirmed none.

Proposed acceptance IDs TFX02, TFX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC02, TC05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]