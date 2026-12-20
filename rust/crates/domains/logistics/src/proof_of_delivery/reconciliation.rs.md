<!-- Logistics reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation for logistics.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Cross-check qualified actuals with canonical shipment, not equal totals or same location.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
Logistics reconciliation contract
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

**Proposed; NotRun.** LT83-01 (NotRun): Dispatch ten crates, admit eight at handover, and accept seven at delivery. Expected: Keep dispatched 10, custody 8, accepted 7 and unresolved differences distinct. LT83-12 (NotRun): Swap two equal-weight consignment or party IDs during migration. Expected: Reject activation while preserving staged originals and prior read history. Module-specific check: reconciliation evidence preserves source edition and completeness; replay does not authorize a physical action.
