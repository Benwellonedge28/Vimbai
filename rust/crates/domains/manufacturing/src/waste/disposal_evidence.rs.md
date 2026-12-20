<!-- Disposal evidence for manufacturing; planned design only, no implementation claimed. -->

# Ownership

This file owns disposal evidence for manufacturing. The pinned owner design declares `src/waste/disposal_evidence.rs` at line 1415.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority.

# Invariants

Require independently verified exact witness and keep protected fields scoped.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Disposal evidence for manufacturing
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred. MC86-16 (NotRun): Read a production-cost report without raw workforce or customer data permission. Expected: Return authorized aggregates and completeness; no protected source details. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
