<!-- Rework request for manufacturing; planned design only, no implementation claimed. -->

# Ownership

This file owns rework request for manufacturing. The pinned owner design declares `src/rework/rework_request.rs` at line 1429.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority.

# Invariants

Create linked successor intent for exact rejected units, preserving original quality state.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Rework request for manufacturing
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: MC86-06 (NotRun): Rework two rejected pieces through successor lot and one passes. Expected: Keep original failure evidence unchanged, accept one new eligible piece under unique lot lineage. MC86-15 (NotRun): Change acceptance evidence so a previously accepted lot is later disputed. Expected: Append hold and correction immediately at current authority; retain original receipt and independently qualify reversal. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
