<!-- Advance component for purchases; planned design only, no implementation claimed. -->

# Ownership

This file owns advance component for purchases. The pinned owner design declares `src/mixed_settlement/advance_component.rs` at line 761.

# Does not own

This file does not own supplier payment, Inventory mutation, statutory assessment or ledger posting.

# Invariants

Consume only independently confirmed advance under scoped original operation.

# Integration

~~~text
authorized receipt, invoice or purchase evidence
   ↓
Advance component for purchases
   ↓
authorized purchase, Payables or Accounting consumer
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: PB85-12 (NotRun): Receive USD 30 supplier credit without unique supported original invoice or owner application. Expected: Keep observed/unapplied; preserve obligation unchanged until exact authorized application. PB85-15 (NotRun): Approved purchase with cash and noncash components, but one witness missing. Expected: Admit confirmed components independently; completion stays unknown with explicit gap. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
