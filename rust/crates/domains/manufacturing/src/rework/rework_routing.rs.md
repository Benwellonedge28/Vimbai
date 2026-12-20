<!-- Rework routing for manufacturing; planned design only, no implementation claimed. -->

# Ownership

This file owns rework routing for manufacturing. The pinned owner design declares `src/rework/rework_routing.rs` at line 1431.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority.

# Invariants

Require approved rework procedure revision scoped to rejected portion only.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Rework routing for manufacturing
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: MC86-01 (NotRun): Publish one routing, approve revision A, then change required inspection in B. Expected: A remains historical; B cannot activate on A approval. MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
