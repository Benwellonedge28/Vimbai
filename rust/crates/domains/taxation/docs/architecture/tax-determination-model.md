# tax determination model

**Proposed / NotRun.** [Named master path, line 3418](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3418); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Bind subject, fact revision, effective cut, jurisdiction, rule and exact arithmetic to decision.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Unknown exemption evidence yields review, not eligible or zero.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns qualified determination state.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/accounting.rs:208` (`pub fn calculate<G: Graph + ?Sized>(`): Tax accounting source exposes a distinct calculation boundary separate from stored return and report operations.

Revision 60 source observation at 2187ba166dcc (blob aa6d99eaebfaeb74f7f1df93ecfd349cd60b7cac): The pinned architecture names tax-determination-model within Taxation.
Proposed qualified behavior: Freeze rule provenance, event scope, evidence and rounding; send pure preview with no liability or recognized accounting effect.

Reconciliation rule: Administrative determination result retains versioned inputs and calculated evidence class, distinct from independently supplied assessment or filing status.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
qualified determination state
   ↓
qualified determination, filing or Accounting consumers
```

# Scalability

No semantic limit is imposed on tax profiles, eligible periods or historical editions. Use explicit budgets, continuation and no silent truncation.

# Determinism

Pin version, unit, policy, effective dates and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped cancellation.

# Errors

Distinguish incomplete, unknown, refused and stale authority.

# Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

# Testing

File-specific proposed acceptance (NotRun): Synthetic calculated result C has an amount and no actual assessment receipt; display calculation candidate and external assessment unknown.

Proposed acceptance IDs TFX01, TFX03, TFX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]