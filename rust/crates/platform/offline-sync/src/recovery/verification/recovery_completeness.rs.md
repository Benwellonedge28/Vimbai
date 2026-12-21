<!-- Recovery completeness; planned design only, no implementation claimed. -->

# Ownership

This file owns recovery completeness for sync recovery. The pinned owner design declares `src/recovery/verification/recovery_completeness.rs` at line 2305.

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Recovery completeness checks stable identities and relationships, not equal aggregate counts. Verify queued changes and visible history at recorded cut separately; exact matching row counts are insufficient. Revision 90: Compare authorized coverage and required dependencies at same cut, and record pending exclusions.

# Integration

~~~text
scoped replica and verified owner receipt
   ↓
Recovery completeness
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

**Proposed; NotRun.** Archived integration scenario: Replace one edge endpoint with a different valid record while retaining identical counts. Expected: Verification detects changed identity/relationship graph, blocks activation and preserves rejected staging evidence. Isolated module check: Use equal counts at each stage but swap one scoped relationship target; mark verification incomplete and retain mismatched staged reference.
