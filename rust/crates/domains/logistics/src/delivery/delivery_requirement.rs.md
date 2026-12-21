<!-- Logistics delivery requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns delivery requirement for logistics.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Pin destination, recipient, native scope and versioned acceptance criteria independently of dispatch count.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
Logistics delivery requirement contract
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

**Proposed; NotRun.** LT83-01 (NotRun): Dispatch ten crates, admit eight at handover, and accept seven at delivery. Expected: Keep dispatched 10, custody 8, accepted 7 and unresolved differences distinct. LT83-15 (NotRun): Make partial delivery and schedule a second attempt. Expected: Only undelivered/rejected remainder is eligible; original accepted units remain unchanged. Module-specific check: delivery requirement evidence preserves source edition and completeness; replay does not authorize a physical action.
