<!-- Delta validation; planned design only, no implementation claimed. -->

# Ownership

This file owns delta validation for sync recovery. The pinned owner design declares `src/delta/generation/delta_validation.rs` at line 1614.

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Validate independently recorded change coverage and predecessor exactness before a generated delta may qualify. Verify authorized scope, manifest bytes and ancestor continuity prior to offering delta.

# Integration

~~~text
scoped replica and verified owner receipt
   ↓
Delta validation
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

**Proposed; NotRun.** Archived integration scenario: Truncate final archive bytes and separately remove a required intermediate backup ancestor. Expected: Both cases are detected before publication/restore; continue using last verified recoverable copy. Isolated module check: Truncate the synthetic generated range after its declared last but one record; report incomplete generation and retain original predecessor.
