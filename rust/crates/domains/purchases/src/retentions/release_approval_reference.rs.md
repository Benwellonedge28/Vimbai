<!-- Release approval reference for purchases; planned design only, no implementation claimed. -->

# Ownership

This file owns release approval reference for purchases. The pinned owner design declares `src/retentions/release_approval_reference.rs` at line 1506.

# Does not own

This file does not own supplier payment, Inventory mutation, statutory assessment or ledger posting.

# Invariants

Enforce authorized precise amount and exact revised conditions before reporting released.

# Integration

~~~text
authorized receipt, invoice or purchase evidence
   ↓
Release approval reference for purchases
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: PB85-13 (NotRun): Reach delivery milestone on order with retained sum but no release approval. Expected: Retention stays held; no payment or accounting receipt inferred. PB85-15 (NotRun): Approved purchase with cash and noncash components, but one witness missing. Expected: Admit confirmed components independently; completion stays unknown with explicit gap. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
