# Responsibility boundaries

**Contract:** TRUST4-TN-03 · **Owner lane:** Tenancy · **Status:** Proposed; runtime verification NotRun.

**Source:** [48. Complete documentation architecture, line 1693](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1693). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Catalogue tenant lifecycle, membership and organisation facts as Tenancy authority; Books keeps Book facts, Platform Identity authenticates and Security decides protected operations.

## Authority and compatibility

Tenancy owns scoped affiliation and organisational facts. Books, Identity, Security and Ledger Core keep their own authorities.

Keep stable scoped IDs and historical revisions; unresolved mappings are inactive.

## Failure and recovery contract

OwnershipBoundaryViolation blocks cross-owner mutation suggested by a local role.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-TN-03-A1)

Tenant admin changes member role; neither legal owner nor ledger balance nor factor activation changes.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
