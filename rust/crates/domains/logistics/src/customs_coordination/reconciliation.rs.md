<!-- Reconciliation for logistics; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation for logistics. The pinned owner design declares `src/customs_coordination/reconciliation.rs` at line 1793.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting.

# Invariants

Compare submitted, held, approved conditional and known released quantities as of authority cut.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
Reconciliation for logistics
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: LT83-06 (NotRun): Submit export documents and receive technical acknowledgment but no authority release. Expected: Status is submitted; do not imply customs clearance or invoke external action. LT83-07 (NotRun): Receive conditional release for only seven of ten units. Expected: Keep three held and preserve applicable conditions; no blanket release. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
