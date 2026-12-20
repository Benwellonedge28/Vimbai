<!-- Material transport cost for costing; planned design only, no implementation claimed. -->

# Ownership

This file owns material transport cost for costing. The pinned owner design declares `src/material_costing/material_transport_cost.rs` at line 1522.

# Does not own

This file does not own stock movements, financial settlement or authoritative posting.

# Invariants

Require proof of actual freight and eligible tracked source, not estimated move.

# Integration

~~~text
authorized Inventory, cost or other owner evidence
   ↓
Material transport cost for costing
   ↓
authorized cost attribution or valuation consumer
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: IC87-05 (NotRun): Compute provisional landed cost with verified freight and missing required duty. Expected: Return known native subtotal and incomplete, not final landed value. IC87-15 (NotRun): Charge same Inventory issue under two incoming cost-source channels. Expected: One qualified economic cost, preserve both witness references; conflicting native amounts remain unresolved. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
