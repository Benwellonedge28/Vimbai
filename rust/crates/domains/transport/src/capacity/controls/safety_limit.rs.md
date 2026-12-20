<!-- Safety limit for transport; planned design only, no implementation claimed. -->

# Ownership

This file owns safety limit for transport. The pinned owner design declares `src/capacity/controls/safety_limit.rs` at line 1098.

# Does not own

This file does not own vehicle operation, custody certification outside scope or financial posting.

# Invariants

Reference independently authorized constraints without sending controls to vehicle operation.

# Integration

~~~text
authorized operator, segment or manifest evidence
   ↓
Safety limit for transport
   ↓
authorized transport or logistics consumer
~~~

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: LT83-04 (NotRun): Reserve two freight slots twice against an available capacity of three in the same segment. Expected: At most one request commits; the other cannot reduce capacity or become fulfilled. LT83-05 (NotRun): Change actual route after booking; required connector vehicle has overlapping bookings. Expected: Revalidate every affected segment; do not silently transfer conflicting commitments. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
