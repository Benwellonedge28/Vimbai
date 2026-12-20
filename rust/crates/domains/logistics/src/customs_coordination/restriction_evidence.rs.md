<!-- restriction evidence for logistics; planned design only, no implementation claimed. -->

# Ownership

This file owns restriction evidence for logistics. The pinned owner design declares `src/customs_coordination/restriction_evidence.rs` at line 1790.

# Does not own

This file does not own stock posting, customs authority, external settlement or ledger posting.

# Invariants

Link the exact authority restrictions and current relevant release decision; absent expiry proof holds.

# Integration

~~~text
authorized shipment, custodian or receiver evidence
   ↓
restriction evidence for logistics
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

**Proposed; NotRun.** Receive conditional release for only seven of ten units. Expected: Keep three held and preserve applicable conditions; no blanket release.
