# security model

**Proposed / NotRun.** [Named master path, line 3434](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3434); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Verify actor, purpose and audience at result release; safe evidence references only.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Revocation between assembly and publication blocks disclosure.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/taxation/TAXATION-DESIGN.md:3434](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3434).

Observed source: Owner master explicitly declares this architecture narrative; prior content keeps planning, filing, settlement and posting distinct.

Required boundary: A tax-preparation draft summary retains independent document-edition review and filing-receipt references; no approved review or local status establishes an external submission or legal determination.

**File-specific proposed acceptance (NotRun):** Fictional stationery tax report draft D@1 reviewed, D@2 amended and no filing receipt. Reader returns review only for D@1, D@2 pending and filing unknown with no actual submission.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns scope-bound tax access and disclosure.

## Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

## Invariants

Revision 60 source observation at 2187ba166dcc (blob 4c4a24d15737b5c645fcb9c1b69085b7a7c3553c): The pinned architecture names security-model within Taxation.
Proposed qualified behavior: Authorize lookups before fetching and again before disclosing; retain no confidential metadata at denied edges.

## Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
scope-bound tax access and disclosure
   ↓
qualified determination, filing or Accounting consumers
```

## Scalability

No semantic limit is imposed on tax profiles, eligible periods or historical editions. Use explicit budgets, continuation and no silent truncation.

## Determinism

Pin version, unit, policy, effective dates and stable ordering.

## Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped cancellation.

## Errors

Distinguish incomplete, unknown, refused and stale authority.

## Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

## Testing

Proposed acceptance IDs TFX10, TFX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
