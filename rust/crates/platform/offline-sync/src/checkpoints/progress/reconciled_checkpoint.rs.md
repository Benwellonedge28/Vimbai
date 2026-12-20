<!-- Reconciled checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciled checkpoint for sync recovery. The pinned owner design declares `src/checkpoints/progress/reconciled_checkpoint.rs` at line 1087.

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Reconciled status requires independent matching owner readback rather than received or applied prefix alone. Require owner to resolve unknown outcomes or conflicts before labelling reconciled; retain per-operation trail. Revision 90: Record both sides' stable IDs and outcome grade before declaring settled; a comparable total is insufficient.

# Integration

~~~text
scoped replica and verified owner receipt
   ↓
Reconciled checkpoint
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

**Proposed; NotRun.** Archived integration scenario: Deliver durable receive evidence for sequences 1 and 3, with no verified/application evidence for 2. Expected: Received contiguous progress is 1; preserve explicit gap. No applied or reconciled progress is inferred. Isolated module check: Record fixture sequences 1 and 2 as applied with only 1 reconciled; reconcile prefix stays 1.
