<!-- Transfer cleanup; planned design only, no implementation claimed. -->

# Ownership

This file owns transfer cleanup for sync recovery. The pinned owner design declares `src/transfer/completion/transfer_cleanup.rs` at line 1714.

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Transfer cleanup may release temporary staged data only after independently observed completion and replay obligations. Never remove referenced recovery segments on transfer cleanup; delete only disposable scratch and preserve evidence as authorized.

# Integration

~~~text
scoped replica and verified owner receipt
   ↓
Transfer cleanup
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

**Proposed; NotRun.** Archived integration scenario: Compaction is requested while a retained incremental backup and admissible replica depend on an old tombstone. Expected: Dependency blocks removal; once legitimately expired, a stale replica requires rebootstrap rather than resurrecting data. Isolated module check: Complete a toy transfer transport while owner does not confirm readback; cleanup retains needed continuation artifacts.
