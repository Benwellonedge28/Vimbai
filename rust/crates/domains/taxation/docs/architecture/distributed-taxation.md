# distributed taxation

**Proposed / NotRun.** [Named master path, line 3433](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3433); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Fence publication by authority, Book, generation and qualified frontier.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Two stale contenders cannot publish separate accepted outcomes over the same basis.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns scoped writer and replication cut.

# Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/accounting.rs:337` (`pub fn list_returns<G: Graph + ?Sized>(`): Tax return listing reads stored records filtered by recorded period, jurisdiction and status.

Revision 60 source observation at 2187ba166dcc (blob d6a7c8fe387f5a4c09404dd42c58800b1bf5f952): The pinned architecture names distributed-taxation within Taxation.
Proposed qualified behavior: Use a fenced writer generation and stable operation identity for assessment/filing and recovery; stale partition cannot assert acceptance.

Reconciliation rule: Record view preserves local return edition and source scope independently of separately supplied remote reconciliation or external authority evidence.

# Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
scoped writer and replication cut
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

File-specific proposed acceptance (NotRun): Synthetic local return R appears with period P but no remote or authority receipt; display local record and leave replication and acceptance unresolved.

Proposed acceptance IDs TFX05, TFX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]