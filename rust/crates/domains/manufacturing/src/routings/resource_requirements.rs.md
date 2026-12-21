<!-- Resource requirements for manufacturing; planned design only, no implementation claimed. -->

# Ownership

This file owns resource requirements for manufacturing. The pinned owner design declares `src/routings/resource_requirements.rs` at line 711.

# Does not own

This file does not own equipment control, stock mutation, financial posting or handling authority.

# Invariants

Check plant, machine and shift capacities independently and re-evaluate overlaps.

# Integration

~~~text
authorized routing, capacity or production evidence
   ↓
Resource requirements for manufacturing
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: MC86-02 (NotRun): Reserve two machine hours twice against a three-hour qualified overlapping capacity window. Expected: At most one reservation commits; exact remaining one hour. MC86-03 (NotRun): One route consumes capacity for downtime already represented in maintenance and in its calendar. Expected: Deduplicate same unavailable interval, preserving two witnesses and a single deduction. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
