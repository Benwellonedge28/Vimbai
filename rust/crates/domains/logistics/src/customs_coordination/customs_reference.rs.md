<!-- Customs reference for logistics; planned design only, no implementation claimed. -->

# Ownership

This file owns customs reference for logistics. The pinned owner design declares `src/customs_coordination/customs_reference.rs` at line 1780.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting.

# Invariants

Bind independently authorized authority, consignment and jurisdiction scope.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
Customs reference for logistics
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: LT83-06 (NotRun): Submit export documents and receive technical acknowledgment but no authority release. Expected: Status is submitted; do not imply customs clearance or invoke external action. LT83-12 (NotRun): Swap two equal-weight consignment or party IDs during migration. Expected: Reject activation while preserving staged originals and prior read history. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
