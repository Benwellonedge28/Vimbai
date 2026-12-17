# Book associations

**Contract:** TRUST3-TN-14 · **Owner lane:** Tenancy · **Status:** Proposed; runtime verification NotRun.

**Source:** [48. Complete documentation architecture, line 1708](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1708). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Associate a Book authority-issued stable ID and current attachment revision to an allowed tenant without copying book contents. Ownership changes require Books evidence and an expected association revision.

## Authority and compatibility

Tenancy supplies scoped membership, organisational facts and associations. It does not issue authentication proof, replace access policy, alter legal ownership, or post money.

Preserve exact scoped IDs and historical revisions across upgrades; ambiguous migration mappings remain inactive and cannot grant broader access.

## Failure and recovery contract

BookAttachmentConflict rejects an attachment based on superseded ownership generation.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-TN-14-A1)

Detach and attach to a governed successor tenant; the previous tenant’s current query no longer returns the book.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Batch 116 reconciliation: protected detachment is not a migration operation

The success path described by TRUST3-TN-14-A1 is superseded for protected Books. An existing legacy detach entry point or stored event is not admission for a protected detach. Preserve the old history and compatibility inventory; do not remove the legacy API in a docs migration. Direct, batch, offline replay and migration entry points must reject the protected detach before mutating association ID, generation, index, memberships, or emitting a success receipt. A possible successor Book uses its own identity and independently authorised lineage handoff; it does not mutate or widen the protected historical association. See the [cutover gates](../../../../../review/BATCH-116-CUTOVER-GATES.md).

