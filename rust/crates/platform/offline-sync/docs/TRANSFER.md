# Transfer

**Contract:** TRUST4-OS-19 · **Owner lane:** Offline Sync · **Status:** Proposed; runtime verification NotRun.

**Source:** [75. Complete documentation architecture, line 2795](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2795). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Bind immutable source, destination and scope, verify staged completeness and then hand off to owner. Before repeat, resolve uncertain destination outcomes under original ID.

## Authority and compatibility

Sync owns staged coordination, replica and transport progress; the original owner decides final domain effects. Security and authoritative identity/tenancy providers retain their respective roles. Pinned legacy behavior and current support must be mapped before rollout.

Preserve original scope, intent, digest, revision and recorded stage. Treat old ambiguous receipts as unqualified, not Applied. Never assume an outcome or silently widen a scope.

## Failure and recovery contract

TransferUnverified leaves result private.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-OS-19-A1)

Interrupt and resume missing chunks; after destination accepts and response is lost, resolve exactly one publication.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Transfer ranges and all-or-nothing staging completion

### Ownership

This file owns range acknowledgments, manifest coverage and isolated handoff.

### Does not own

This file does not own authorizing the destination business effect or creating financial receipts.

### Invariants

Each transfer freezes source edition, Book scope and destination. A range accepted locally is resumable progress, not import; partial manifests cannot enter owner application. Retry reports missing acknowledgments and verifies original bytes, not a new source version. Changed scope or revision requires a distinct reviewed transfer.

### Integration

~~~text
Approved transfer manifest and retained chunk acknowledgments
   ↓
Transfer ranges and all-or-nothing staging completion
   ↓
Authorized destination owner
~~~

### Scalability

Use bounded streaming and persistent exact covered ranges; reject overlaps with inconsistent bytes.

### Determinism

Original transfer ID, offsets, manifest revision and destination pin identify restarts.

### Resource safety

Keep incomplete content private and revalidate scope before owner handoff.

### Errors

ChunkConflict, TransferIncomplete, DestinationScopeChanged.

### Serialization

Transfer, manifest and scope IDs, exact acknowledged ranges and separate owner result.

### Testing

**Proposed; NotRun.** After two of three chunks resume only missing third range; partial state produces no owner effect, and changed second range conflicts.
