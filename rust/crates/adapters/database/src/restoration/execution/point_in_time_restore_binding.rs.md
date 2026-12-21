<!-- Point in time restore binding; planned design only, no implementation claimed. -->

# Ownership

This file owns point in time restore binding for db recovery. The pinned owner design declares `src/restoration/execution/point_in_time_restore_binding.rs` at line 2328.

# Does not own

This file does not own financial validation, access grants, replica policy or active writer routing.

# Invariants

Restore qualification matches the explicitly requested cut and retained ancestry rather than the closest visible artifact. Select one cut consistently across records, receipts and relationships. Unsupported point-in-time recovery returns unavailable. Revision 91: Prove contiguous recovery coverage up to requested cut; partial log cannot qualify exact cut.

# Integration

~~~text
authorised storage caller and resolved backend capability
   ↓
Point in time restore binding
   ↓
authorised owner or isolated recovery coordinator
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

**Proposed; NotRun.** Archived integration scenario: Export multiple chunks while one source record changes after the snapshot cut. Expected: All records and relationships match the original cut; a resumed cursor cannot silently read from the new cut. Isolated module check: Give an isolated restore request at C9 with latest qualified backup only at C8; retain C8 and describe C9 unverified.
