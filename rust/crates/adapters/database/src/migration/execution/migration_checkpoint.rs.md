<!-- Migration checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns migration checkpoint for db recovery. The pinned owner design declares `src/migration/execution/migration_checkpoint.rs` at line 1882.

# Does not own

This file does not own financial validation, access grants, replica policy or active writer routing.

# Invariants

A checkpoint records independently observed durable migration progress rather than accepted work promises. Advance durable checkpoint only after corresponding range commits, with source and target mapping versions bound. Revision 91: Tie last key and verified cursor to pinned plan and source digest; refuse provenance mismatch.

# Integration

~~~text
authorised storage caller and resolved backend capability
   ↓
Migration checkpoint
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

**Proposed; NotRun.** Archived integration scenario: Crash after committing a backfill range but before the client receives its reply, then resume with concurrent writes. Expected: Committed range is recognized by durable progress; newer writes survive; incompatible client remains blocked. Isolated module check: Mark batch A confirmed and batch B staged; restart returns A as the last checkpoint and B as incomplete without resetting or replaying A.
