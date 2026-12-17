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
