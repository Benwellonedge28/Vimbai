# Tenant lifecycle

**Contract:** TRUST3-TN-05 · **Owner lane:** Tenancy · **Status:** Proposed; runtime verification NotRun.

**Source:** [48. Complete documentation architecture, line 1714](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1714). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Use Provisioning, Active, Suspended and Archived. Require expected revision plus reason on transitions; only Active admits normal writes; archival preserves historical references.

## Authority and compatibility

Tenancy supplies scoped membership, organisational facts and associations. It does not issue authentication proof, replace access policy, alter legal ownership, or post money.

Preserve exact scoped IDs and historical revisions across upgrades; ambiguous migration mappings remain inactive and cannot grant broader access.

## Failure and recovery contract

InvalidTenantTransition rejects direct Archive from Provisioning; race returns RevisionConflict.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-TN-05-A1)

An admitted write pauses, then suspension commits; write revalidates and publishes no effect.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Effective-dated tenant parent history

### Ownership

This file owns effective tenant and organisation lifecycle/parent relationships.

### Does not own

This file does not own reclassifying earlier reports or granting historical users current access.

### Invariants

Approved moves record their own effective revision and parent lineage. A historical report resolves the parent as of its cut, while live access uses latest applicable membership and active scope. Reject cycles and mixed revision parent decisions. No move rewrites previously approved reporting hierarchy.

### Integration

~~~text
Approved tenant transition and effective-dated parent chain
   ↓
Effective-dated tenant parent history
   ↓
Historical reporting and current access resolution
~~~

### Scalability

Traverse parent chains with a stable cut and explicit completeness; incomplete imports remain provisional.

### Determinism

Bind prior/new parent, effective date, authority revision and cut on snapshots.

### Resource safety

Guard relation changes and suppress protected descendant summaries when current authority fails.

### Errors

HierarchyCycle, ParentHistoryIncomplete, RevisionConflict.

### Serialization

Tenant and parent IDs, effective interval, operation and prior revision linkage.

### Testing

**Proposed; NotRun.** Move unit after period close: earlier approved report still identifies old parent; fresh access after move checks current authority.
