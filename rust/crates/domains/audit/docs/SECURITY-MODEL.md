# Security model

**Contract:** TRUST4-AU-08 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4144](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4144). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Resolve tenant, engagement, effect and exact revision permissions separately for reading, review, release and custody. Recheck at irreversible boundary.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

SecurityAuthorityStale prevents release.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-08-A1)

Reviewer loses release rights after signing draft; no public issue and evidence stays private.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/audit/AUDIT-DESIGN.md:4144](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L4144).

Observed source: Owner master explicitly declares this document. The prior narrative has separate reading, review and release authority outcomes.

Required boundary: Retain review status and publication evidence as independently issued administrative records, tied to exact report editions. A previously reviewed draft without separate publication record remains unpublished.

**File-specific proposed acceptance (NotRun):** A stationery audit report R@1 reviewed and R@2 amended; R@2 lacks release record. Reader displays R@1 review historically, R@2 pending, no published status or actual publication.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns protected Audit access boundaries.

## Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

## Invariants

Revision 54 source observation at 2187ba166dcc (blob 8ce883703668799d6399b9f294217113a6239948): The design captures the Audit security boundary.
Proposed protected behavior: Resolve read/write/disclose separately and deny revoked or stale designations, without exposing presence through error differences.

## Integration

```text
authorized scoped source evidence
   ↓
protected Audit access boundaries
   ↓
qualified assurance and reporting consumers
```

## Scalability

No semantic limit is imposed on evidence units or historical editions. Charge explicit resource budgets.

## Determinism

Freeze versioned assumptions, scope, units and stable ordering.

## Resource safety

Use bounded Safe Rust and do not hold mutation locks while waiting for other owners.

## Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

## Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

## Testing

Proposed acceptance IDs ASX08, ASX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
