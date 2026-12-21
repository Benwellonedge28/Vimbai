<!-- Snapshot manifest binding; planned design only, no implementation claimed. -->

# Ownership

This file owns snapshot manifest binding for sync recovery. The pinned owner design declares `src/snapshots/snapshot_manifest_binding.rs` at line 1580.

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Snapshot manifest binds exact subsidiary range references and scoped source cut; matching names do not prove completeness. Verify against Books manifest and actual content; Offline Sync does not introduce a competing container format. Revision 90: Check every required artifact against its declared reference before enabling activation.

# Integration

~~~text
scoped replica and verified owner receipt
   ↓
Snapshot manifest binding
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

**Proposed; NotRun.** Archived integration scenario: Truncate final archive bytes and separately remove a required intermediate backup ancestor. Expected: Both cases are detected before publication/restore; continue using last verified recoverable copy. Isolated module check: Leave a required historical range absent in isolated snapshot with correct manifest labels; verification stays partial and old qualified snapshot retained.
