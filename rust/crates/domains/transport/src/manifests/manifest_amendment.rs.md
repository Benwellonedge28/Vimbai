<!-- Transport manifest amendment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns manifest amendment for transport.

# Does not own

This file does not own vehicle operation, custody certification outside scope or financial posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Append authorized amendment and invalidate stale route-dependent qualification.

# Integration

~~~text
authorized operator, segment or manifest evidence
   ↓
Transport manifest amendment contract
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

**Proposed; NotRun.** LT83-05 (NotRun): Change actual route after booking; required connector vehicle has overlapping bookings. Expected: Revalidate every affected segment; do not silently transfer conflicting commitments. LT83-13 (NotRun): Receive signed delivery proof for a prior revision after damage and rerouting. Expected: Keep historical proof but do not apply to changed custody/version or infer current acceptance. Module-specific check: manifest amendment evidence preserves source edition and completeness; replay does not authorize a physical action.
