# Ownership

This file owns resource consumption capture for costing.

Exact owner placement: `src/cost_capture/resource_consumption_capture.rs`, pinned master line 761.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 761 specifies src/cost_capture/resource_consumption_capture.rs.

Required behavior: Consume verified quantity evidence only once; no Inventory mutations.

Capture exact resource quantity and eligible cost rate separately from physical inventory write and verified accounting result. Link source consumption operation and lot/work-step revisions.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
resource consumption capture for costing
   ↓
authorized cost attribution or valuation consumer
```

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

File-specific proposed acceptance (NotRun): Owner attests 5 service units at exact USD2 per unit on job J, yielding USD10 eligible Costing amount. Return no inference that Inventory changed stock or Accounting posted; swap source operation and require requalification.

Shared scoped acceptance context: [J](../../COSTING-ACCEPTANCE-149.md#j) (NotRun).

Original acceptance context: IC87-04 (NotRun): Retry the original Inventory consumption/valuation operation after response loss. Expected: Only one durable source consumption; recover exact stored layers and receipts. IC87-15 (NotRun): Charge same Inventory issue under two incoming cost-source channels. Expected: One qualified economic cost, preserve both witness references; conflicting native amounts remain unresolved.


---



### Revision 87: resource consumption capture for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 761.

Consume verified quantity evidence only once; no Inventory mutations.

Acceptance: IC87-04 (NotRun): Retry the original Inventory consumption/valuation operation after response loss. Expected: Only one durable source consumption; recover exact stored layers and receipts. IC87-15 (NotRun): Charge same Inventory issue under two incoming cost-source channels. Expected: One qualified economic cost, preserve both witness references; conflicting native amounts remain unresolved.
