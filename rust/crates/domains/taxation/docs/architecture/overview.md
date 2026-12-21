# overview

**Proposed / NotRun.** [Named master path, line 3416](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3416); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Taxation qualifies scoped determinations and evidence; Accounting/Ledger own financial recognition.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Synthetic approved assessment creates no journal by itself.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns tax system component boundaries.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/lib.rs:17` (`pub mod compliance;`): Taxation root distinguishes accounting, compliance, planning and rate modules as separate named owners.

Revision 60 source observation at 2187ba166dcc (blob c50eab3af3309e1f9a11f2d26e95ada316f97bdf): The pinned architecture names overview within Taxation.
Proposed qualified behavior: Split rate provenance, calculation, assessment, issue and filing from Accounting and settlement and use verifiable type states each time.

Reconciliation rule: Administrative tax record overview retains obligation, draft return, assessment evidence and posting references as distinct classes; a module label is not an authority decision.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
tax system component boundaries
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

File-specific proposed acceptance (NotRun): Synthetic obligation O and return draft R share period; show separate records and no filed or paid status inferred.

Proposed acceptance IDs TFX01, TFX04, TFX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]