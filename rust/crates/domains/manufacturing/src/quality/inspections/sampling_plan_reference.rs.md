<!-- Sampling plan reference for manufacturing; planned design only, no implementation claimed. -->

# Ownership

This file owns sampling plan reference for manufacturing. The pinned owner design declares `src/quality/inspections/sampling_plan_reference.rs` at line 1275.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority.

# Invariants

Bind authorized sample coverage; do not silently generalize sampled evidence beyond policy.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Sampling plan reference for manufacturing
   ↓
authorized Manufacturing, Inventory or Costing consumer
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. MC86-07 (NotRun): Recall a known defective input split across two lots with only one complete genealogy. Expected: List witnessed affected outputs and explicitly incomplete reachability; no false clean result. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
