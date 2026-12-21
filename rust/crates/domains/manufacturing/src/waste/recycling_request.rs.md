<!-- Recycling request for manufacturing; planned design only, no implementation claimed. -->

# Ownership

This file owns recycling request for manufacturing. The pinned owner design declares `src/waste/recycling_request.rs` at line 1413.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority.

# Invariants

Record authorized intent only and wait for independently identified disposition proof.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Recycling request for manufacturing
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred. MC86-14 (NotRun): Backflush stock consumption with lost Inventory result, then retry using original operation. Expected: Recover original qualified movement; no new stock or costing effect. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
