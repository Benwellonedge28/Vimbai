# Privacy model

**Contract:** TRUST4-AU-09 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4145](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4145). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Collect minimum admittable fields and derive purpose-bound redacted projections before disclosure. Distinguish withholding, suppression and erasure proof.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

PrivacyProjectionNotAuthorized excludes unauthorized identifiers.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-09-A1)

Report recipient receives report without requesting excluded source identifier successfully.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/audit/AUDIT-DESIGN.md:4145](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L4145).

Observed source: Master explicitly declares this owner-local privacy narrative, whose existing text distinguishes minimum admissible fields from evidence facts.

Required boundary: Ordinary audit report editions contain separate review outcome and source-document reference fields; the exported administrative summary may omit a restricted reference while preserving that field's independent status without pretending it is erased.

**File-specific proposed acceptance (NotRun):** Fixture report contains a reviewed aggregate and a restricted synthetic source ID. A permitted summary contains the aggregate only; source ID is neither returned nor asserted erased from the source owner.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns purpose-limited disclosure guards.

## Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

## Invariants

Revision 54 source observation at 2187ba166dcc (blob 7d0c6a69fbf10a06d047d8caf17793700513d923): The design defines Audit privacy separately from authorization state.
Proposed protected behavior: Authorize before fetching bytes, names, existence or counts; before releasing staged exports revalidate recipient, purpose and current policy epoch.

## Integration

```text
authorized scoped source evidence
   ↓
purpose-limited disclosure guards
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

Proposed acceptance IDs ASX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
