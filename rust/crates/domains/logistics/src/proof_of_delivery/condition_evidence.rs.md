<!-- Logistics condition evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns condition evidence for logistics.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Retain original qualified observations and approved correction rather than overwrite.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
Logistics condition evidence contract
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

**Proposed; NotRun.** LT83-03 (NotRun): Receive two different seal observations under the same shipment and source event. Expected: Quarantine conflict and leave custody condition unresolved. LT83-13 (NotRun): Receive signed delivery proof for a prior revision after damage and rerouting. Expected: Keep historical proof but do not apply to changed custody/version or infer current acceptance. Module-specific check: condition evidence evidence preserves source edition and completeness; replay does not authorize a physical action.
