<!-- Transport passenger allocation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns passenger allocation for transport.

# Does not own

This file does not own vehicle operation, custody certification outside scope or financial posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Apply distinct reservation and scope rules while minimizing identity disclosed to downstream consumer.

# Integration

~~~text
authorized operator, segment or manifest evidence
   ↓
Transport passenger allocation contract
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

**Proposed; NotRun.** LT83-04 (NotRun): Reserve two freight slots twice against an available capacity of three in the same segment. Expected: At most one request commits; the other cannot reduce capacity or become fulfilled. LT83-14 (NotRun): Open an authorized report without permission to see passenger names or POD images. Expected: Expose scoped totals/coverage only, without identifying source attachments. Module-specific check: passenger allocation evidence preserves source edition and completeness; replay does not authorize a physical action.
