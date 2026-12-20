<!-- Interrupted push; planned design only, no implementation claimed. -->

# Ownership

This file owns interrupted push for sync recovery. The pinned owner design declares `src/recovery/interrupted_operations/interrupted_push.rs` at line 2290.

# Does not own

This file does not own database commit, financial posting, cryptography or user entitlements.

# Invariants

Interrupted push maps uncertainty to original key and does not infer owner refusal or success. Retry same identity only after scoped receipt lookup; a dropped connection does not establish missing acceptance. Revision 90: Resolve acceptance by original ID and digest; do not mint new operation on lost response.

# Integration

~~~text
scoped replica and verified owner receipt
   ↓
Interrupted push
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

**Proposed; NotRun.** Archived integration scenario: Commit succeeds, then response is lost. Expected: Recover original receipt and one posting. Failed authoritative lookup keeps OutcomeUnknown; no second posting. Isolated module check: Stage fake operation P under O4, lose reply, then verify original owner result once and no replacement operation.
