# Ownership

This file owns estimated cost capture for costing.

Exact owner placement: `src/cost_capture/estimated_cost_capture.rs`, pinned master line 762.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 762 specifies src/cost_capture/estimated_cost_capture.rs.

Required behavior: Preserve assumption and estimate chain, never substitute for verified resource consumption.

Estimated costs remain separately labeled with assumption revision and cannot be substituted for measured actuals without owner correction or evidence.

# Integration

```text
authorized Inventory, cost or other owner evidence
   ↓
estimated cost capture for costing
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

File-specific proposed acceptance (NotRun): Capture USD14 estimate E1 and subsequently receive qualified USD15 actual A1. Use eligible USD15 exactly once, keep E1 visible historically and never sum USD29 as actual.

Shared scoped acceptance context: [C](../../COSTING-ACCEPTANCE-149.md#c) (NotRun).

Original acceptance context: IC87-05 (NotRun): Compute provisional landed cost with verified freight and missing required duty. Expected: Return known native subtotal and incomplete, not final landed value. IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred.


---



### Revision 87: estimated cost capture for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 762.

Preserve assumption and estimate chain, never substitute for verified resource consumption.

Acceptance: IC87-05 (NotRun): Compute provisional landed cost with verified freight and missing required duty. Expected: Return known native subtotal and incomplete, not final landed value. IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred.
