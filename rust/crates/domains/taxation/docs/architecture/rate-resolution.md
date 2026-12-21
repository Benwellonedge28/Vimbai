# rate resolution

**Proposed / NotRun.** [Named master path, line 3422](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3422); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Select authorized rate by exact effective period and conditions, preserving provenance.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Missing historic rate cannot be replaced with current rate or zero.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns effective tax-rate decision.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/accounting.rs:90` (`pub fn list_rates<G: Graph + ?Sized>(`): Tax accounting exposes a stored rate-reference list boundary separate from calculations.

Revision 60 source observation at 2187ba166dcc (blob 3588113823cce90b4541e3a58a8d202e80e93a5a): The pinned architecture names rate-resolution within Taxation.

Proposed qualified behavior: Differentiate reviewed zero, exempt, not applicable, missing and conflicting; do not guess legacy defaults.

Revision 48 source observation at 2187ba166dcc (blob 3588113823cce90b4541e3a58a8d202e80e93a5a): Dedicated rate-resolution design coexists with fallback implementation.
Proposed protected behavior: Choose by jurisdiction, tax class, effective interval and approval priority; unresolved tie is Indeterminate, not first match.

Reconciliation rule: Historical rate catalog records retain original source reference, edition and observed applicability metadata; a listed record does not itself establish legally applicable treatment.

# Integration

```text
authorized tax and period evidence
   ↓
effective tax-rate decision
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

File-specific proposed acceptance (NotRun): Synthetic catalog entry R exists without separate professional or authority confirmation; display reference metadata and no inferred applicability.

Proposed acceptance IDs TFX01, TFX02, TFX03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC01, TC02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]