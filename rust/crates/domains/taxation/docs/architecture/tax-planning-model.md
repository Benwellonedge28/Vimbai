# tax planning model

**Proposed / NotRun.** [Named master path, line 3431](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3431); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Label projections according to explicit scenario assumptions and versioned inputs.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

A favorable scenario cannot change existing assessment or Ledger.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns advisory tax scenario controls.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/planning.rs:70` (`field(right, "created_date")`): The strategy list orders stored records by creation date and then identifier without demonstrating which scenario revision a reviewed document used.

Revision 60 source observation at 2187ba166dcc (blob 27fac01f044cf88888eb4e131e3a166d1627aa2f): The pinned architecture names tax-planning-model within Taxation.
Proposed qualified behavior: Keep estimates, conditional rates and accepted results separately identified; no actionable statutory or cash conclusions from modeled totals.

Reconciliation rule: Keep creation-order listing compatible; for a planning document bind immutable selected strategy revisions and scenario identifier separately from list position. Latest record creation never automatically replaces an earlier snapshot reference.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
advisory tax scenario controls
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

File-specific proposed acceptance (NotRun): Synthetic strategy S1 on D1 is referenced by document P. Insert S2 on D2; list order changes but P continues to reference S1 until a separately identified P2 is created.

Proposed acceptance IDs TFX02, TFX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]