# Ownership

This file owns indirect cost capture for costing.

Exact owner placement: `src/cost_capture/indirect_cost_capture.rs`, pinned master line 760.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 760 specifies src/cost_capture/indirect_cost_capture.rs.

Required behavior: Use approved pool and linked evidence without internally authorizing posting.

Keep indirect pool membership and allocation driver version authenticated separately from direct attribution. A component already consumed directly cannot re-enter the pool as fresh cost.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
indirect cost capture for costing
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

File-specific proposed acceptance (NotRun): For pool USD30 approved across two objects, import component S already fully direct to O1; refuse reuse unless a distinct eligible portion is authorized, leaving total direct+indirect conserved.

Shared scoped acceptance context: [G](../../COSTING-ACCEPTANCE-149.md#g) (NotRun).

Original acceptance context: IC87-05 (NotRun): Compute provisional landed cost with verified freight and missing required duty. Expected: Return known native subtotal and incomplete, not final landed value. IC87-06 (NotRun): Allocate USD 10 ancillary cost to three equal eligible native portions. Expected: Apply declared stable cent rounding conserving 10; exact scopes retained.


---



### Revision 87: indirect cost capture for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 760.

Use approved pool and linked evidence without internally authorizing posting.

Acceptance: IC87-05 (NotRun): Compute provisional landed cost with verified freight and missing required duty. Expected: Return known native subtotal and incomplete, not final landed value. IC87-06 (NotRun): Allocate USD 10 ancillary cost to three equal eligible native portions. Expected: Apply declared stable cent rounding conserving 10; exact scopes retained.
