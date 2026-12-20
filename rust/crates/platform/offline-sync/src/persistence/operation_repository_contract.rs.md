<!-- Operation repository contract; planned design only, no implementation claimed. -->

# Ownership

This file owns operation repository contract for sync recovery. The pinned owner design declares `src/persistence/operation_repository_contract.rs` at line 1941.

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Persist immutable source operation identity and its own observed outcome; repeated equivalent data is not identity. Persist original ID, scoped fingerprint, stage and authoritative receipt; collision never changes original record.

# Integration

~~~text
scoped replica and verified owner receipt
   ↓
Operation repository contract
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

**Proposed; NotRun.** Archived integration scenario: Race same operation twice, then reuse its key with changed content. Expected: One effect, one stable receipt, and a typed collision for changed content; independent Books cannot retrieve each other's receipt. Isolated module check: Store two synthetic work items with matching values but different IDs; replay first and verify exact status with neither item merged.
