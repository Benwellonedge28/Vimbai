# domain boundaries

**Proposed / NotRun.** [Named master path, line 3417](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3417); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Consume versioned policy and supplied facts; separate decision, filing proof and custody.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Numeric answer cannot file a return or move funds.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns tax and other component authority.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 0024fe50ed3209ee1bc157d2b60515c8808f33a4): The pinned architecture names domain-boundaries within Taxation.
Proposed qualified behavior: Taxation owns statutory state/interpretation bindings; Accounting and Ledger handle recognition, Regulatory tracks corporate evidence and Banking observes settlement.

Observed pinned source `rust/crates/domains/taxation/src/lib.rs:16` (`pub mod accounting;`): Domain root declares accounting, compliance, planning and rates as separate modules.

Reconciliation rule: Typed administrative records retain distinction among return, obligation and modeled assessment evidence; module exports do not establish a regulator decision.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
tax and other component authority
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

File-specific proposed acceptance (NotRun): Synthetic return and obligation records share company and period but remain distinct record kinds and do not confirm each other.

Proposed acceptance IDs TFX04, TFX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
