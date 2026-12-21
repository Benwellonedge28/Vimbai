<!-- Staging restore; planned design only, no implementation claimed. -->

# Ownership

This file owns staging restore for db recovery. The pinned owner design declares `src/restoration/execution/staging_restore.rs` at line 2325.

# Does not own

This file does not own financial validation, access grants, replica policy or active writer routing.

# Invariants

Restore staging confines records and observations to candidate identity and never activates it. Create new isolated target without replacement; deny workers, publishers and active sessions until independent activation. Revision 91: Use isolated destination and preserve prior active pointer through interruption.

# Integration

~~~text
authorised storage caller and resolved backend capability
   ↓
Staging restore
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

**Proposed; NotRun.** Archived integration scenario: Publish a verified isolated PostgreSQL schema when another schema is already active. Expected: Isolated receipt is recorded, active routing stays unchanged, old schema is not replaced and no external events are emitted. Isolated module check: With active synthetic generation A, restore candidate C into an isolated slot; observe C staged and A untouched.
