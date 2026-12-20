<!-- Checkpoint descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns checkpoint descriptor for sync recovery. The pinned owner design declares `src/checkpoints/checkpoint_descriptor.rs` at line 1076.

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Descriptor names exact scope, generation and stage kind while actual current coverage comes from observed owner evidence. Encode cursor, stage, evidence reference and shape version; reject tuples missing tenant, stream or generation. Revision 90: State stream, generation, selection and provenance; prohibit adoption of foreign or stale context.

# Integration

~~~text
scoped replica and verified owner receipt
   ↓
Checkpoint descriptor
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

**Proposed; NotRun.** Archived integration scenario: Deliver durable receive evidence for sequences 1 and 3, with no verified/application evidence for 2. Expected: Received contiguous progress is 1; preserve explicit gap. No applied or reconciled progress is inferred. Isolated module check: Use matching display names for synthetic descriptor C1 in two scope generations; verify only the exact generation qualifies.
