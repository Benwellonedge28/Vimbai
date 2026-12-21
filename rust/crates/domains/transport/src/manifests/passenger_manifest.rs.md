<!-- Transport passenger manifest contract; planned design only, no implementation claimed. -->

# Ownership

This file owns passenger manifest for transport.

# Does not own

This file does not own vehicle operation, custody certification outside scope or financial posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Keep qualified scope and consumption counts separate from protected passenger identities.

# Integration

~~~text
authorized operator, segment or manifest evidence
   ↓
Transport passenger manifest contract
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

**Proposed; NotRun.** LT83-14 (NotRun): Open an authorized report without permission to see passenger names or POD images. Expected: Expose scoped totals/coverage only, without identifying source attachments. LT83-16 (NotRun): Reconcile trip with explicit zero cargo and another with missing manifest evidence. Expected: Report observed zero and missing coverage separately; no inferred completion. Module-specific check: passenger manifest evidence preserves source edition and completeness; replay does not authorize a physical action.
