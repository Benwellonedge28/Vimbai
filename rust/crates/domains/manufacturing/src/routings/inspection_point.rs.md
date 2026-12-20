<!-- Inspection point for manufacturing; planned design only, no implementation claimed. -->

# Ownership

This file owns inspection point for manufacturing. The pinned owner design declares `src/routings/inspection_point.rs` at line 710.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority.

# Invariants

Require current exact quality specification and canonical stage identity before admitting phase.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Inspection point for manufacturing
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: MC86-01 (NotRun): Publish one routing, approve revision A, then change required inspection in B. Expected: A remains historical; B cannot activate on A approval. MC86-04 (NotRun): Record ten pieces produced, eight inspected pass and two quarantined. Expected: Keep produced 10 and quality-admitted 8; no stock receipt or sale inferred. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
