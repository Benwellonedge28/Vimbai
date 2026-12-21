<!-- Recovery result; planned design only, no implementation claimed. -->

# Ownership

This file owns recovery result for sync recovery. The pinned owner design declares `src/recovery/recovery_result.rs` at line 2286.

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Recovery result qualifies verified restored data independently of current active generation and runtime readiness. Return restored and active as distinct claims; specifically record unresolved unknowns and nondelivered content. Revision 90: State what was restored, what remains uncertain and which mutation authority is active; partial is not complete.

# Integration

~~~text
scoped replica and verified owner receipt
   ↓
Recovery result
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

**Proposed; NotRun.** Archived integration scenario: Restore generation A after its authority was revoked, while B is live; attempt activation of recovered generation C. Expected: A never resumes writes. C needs fresh authority and atomic generation change; exactly one active writer remains. Isolated module check: Restored isolated G1 passes verification; while G2 remains active report G1 restored and not activated.
