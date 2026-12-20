<!-- Recycling confirmation for inventory; planned design only, no implementation claimed. -->

# Ownership

This file owns recycling confirmation for inventory. The pinned owner design declares `src/disposition/recycling/recycling_confirmation.rs` at line 1493.

# Does not own

This file does not own physical custody outside scope, payment, independent legal title change or ledger posting.

# Invariants

Admit exact recycled portion and preserve residual, without asserting cash or ledger.

# Integration

~~~text
authorized stock, ownership or qualified valuation evidence
   ↓
Recycling confirmation for inventory
   ↓
authorized inventory, Costing or Accounting consumer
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: IC87-08 (NotRun): Observe physical scrap of 3 but no verified recovery or disposal financial evidence. Expected: Keep lost quantity and independently unresolved actual value; no money, stock recovery or posting inferred. IC87-13 (NotRun): Reach a location with damaged stock on an unresolved hold and request disposition. Expected: Do not treat proposed disposition as executed; preserve hold and independently approved proof. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
