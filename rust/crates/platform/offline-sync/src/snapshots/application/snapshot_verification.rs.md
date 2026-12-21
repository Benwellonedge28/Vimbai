<!-- Snapshot verification; planned design only, no implementation claimed. -->

# Ownership

This file owns snapshot verification for sync recovery. The pinned owner design declares `src/snapshots/application/snapshot_verification.rs` at line 1591.

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Snapshot verification compares exact object identities and linked state at same cut, not only object counts. Compare expected Book, dependencies, stage receipts and original operations before marking verification complete. Revision 90: Verify actual staged artifact and scope coverage, not only manifest presence.

# Integration

~~~text
scoped replica and verified owner receipt
   ↓
Snapshot verification
   ↓
authorised Book replica or owner reconciliation
~~~

# Scalability

No semantic limit is imposed on history length, generation count or eligible operation volume. Page by stable seek position and enforce configurable budgets with explicit resumable failure.

# Determinism

Use pinned scope, schema, evidence revision and stable ordering. Replays cannot depend on arrival time or wall clock without an explicit captured policy input.

# Resource safety

Use Safe Rust only. Stream bounded pages, use checked sizes and release handles on cancellation; committed data and original evidence survive aborted attempts.

# Errors

Distinguish unsupported, invalid scope, conflict, budget exhaustion, unavailable and unknown commitment. Do not infer success from absent evidence or disclose records through errors.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, relevant cut or generation, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Archived integration scenario: Replace one edge endpoint with a different valid record while retaining identical counts. Expected: Verification detects changed identity/relationship graph, blocks activation and preserves rejected staging evidence. Isolated module check: Keep equal fixture counts but swap one linked child identity in staged S7; refuse verification and preserve existing active snapshot.
