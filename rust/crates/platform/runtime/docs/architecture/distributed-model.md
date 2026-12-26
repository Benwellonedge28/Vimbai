# Distributed model

**Contract:** TRUST4-RT-03 · **Owner lane:** Runtime · **Status:** Proposed; runtime verification NotRun.

**Source:** [47. Documentation architecture, line 2025](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/runtime/RUNTIME-DESIGN.md#L2025). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Lease versioned ownership for distributed jobs and carry fence to durable result; acknowledge remote progress only with peer evidence. Quorum policy governs authoritative actions.

## Authority and compatibility

Runtime owns coordination and resource accounting only; it never grants domain authority or creates a posting. This path is a design proposal for the pinned layout.

Use safe Rust for future implementation. Preserve task identity, scoped leases and classified outcomes through compatible changes.

## Failure and recovery contract

PartitionedAuthority freezes work requiring majority; never elect by wall-clock alone.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-RT-03-A1)

Split a three-participant test into one and two; minority cannot publish authoritative job state.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Placement eligibility before promotion

### Ownership

This file owns eligible peer selection and fenced runtime coordination handoff.

### Does not own

This file does not own data residency policy, generating domain receipts, or granting trust.

### Invariants

Promotion requires current approved residency and applied/verified coverage at the requested boundary. Free capacity, transport receipts and received-only replication never substitute. Replacement fences the old epoch at final owner publication.

### Integration

~~~text
Placement decision, peer evidence and scope registry
   ↓
Placement eligibility before promotion
   ↓
Runtime coordinator and authoritative provider
~~~

### Scalability

Filter eligible nodes before comparing capacity; bound probing with an unresolved state.

### Determinism

Pin policy revision, candidate epoch and exact applied coverage frontier.

### Resource safety

Refuse promotion when locality, authority or applied continuity is unverified.

### Errors

PeerOutsideResidency, CoverageIncomplete, StaleEpoch.

### Serialization

Placement decision and scope, candidate node and epoch, received and verified-applied positions.

### Testing

**Proposed; NotRun.** Partition leaves reachable nonresident peer ineligible. Eligible peer that only received state cannot activate. After qualified promotion to epoch 13, epoch 12 cannot publish.
