<!-- Logistics location evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns location evidence for logistics.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Check qualified receiving location and intended scope; no broad exposure of precise coordinates.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
Logistics location evidence contract
   ↓
authorized logistics, Inventory or Costing consumer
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

**Proposed; NotRun.** LT83-13 (NotRun): Receive signed delivery proof for a prior revision after damage and rerouting. Expected: Keep historical proof but do not apply to changed custody/version or infer current acceptance. LT83-14 (NotRun): Open an authorized report without permission to see passenger names or POD images. Expected: Expose scoped totals/coverage only, without identifying source attachments. Module-specific check: location evidence evidence preserves source edition and completeness; replay does not authorize a physical action.
