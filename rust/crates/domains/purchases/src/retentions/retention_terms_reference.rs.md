<!-- Retention terms reference for purchases; planned design only, no implementation claimed. -->

# Ownership

This file owns retention terms reference for purchases. The pinned owner design declares `src/retentions/retention_terms_reference.rs` at line 1501.

# Does not own

This file does not own supplier payment, Inventory mutation, statutory assessment or ledger posting.

# Invariants

Pin exact supplier terms and release criteria independently of gross liability.

# Integration

~~~text
authorized receipt, invoice or purchase evidence
   ↓
Retention terms reference for purchases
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: PB85-07 (NotRun): Acknowledge order revision A but change supplier terms in revision B. Expected: Do not carry A's acknowledgement or qualified order state to B without new evidence. PB85-13 (NotRun): Reach delivery milestone on order with retained sum but no release approval. Expected: Retention stays held; no payment or accounting receipt inferred. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
