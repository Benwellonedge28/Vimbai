<!-- Licence reference for procurement; planned design only, no implementation claimed. -->

# Ownership

This file owns licence reference for procurement. The pinned owner design declares `src/qualification/licence_reference.rs` at line 878.

# Does not own

This file does not own external communication, budget issuance, receipt mutation or ledger posting.

# Invariants

Record competent source and authorized effective evidence, not a legal determination.

# Integration

~~~text
authorized supplier, requirement or offer evidence
   ↓
Licence reference for procurement
   ↓
authorized procurement, Budgeting or purchase-order consumer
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: PB85-02 (NotRun): Change scoring criteria after opening and attempt to reuse prior approval. Expected: Reject stale approval; preserve issued criteria and governed change path. PB85-04 (NotRun): Award only seven units from an authorized ten-unit requirement, leaving a challenge open on another lot. Expected: Conserve distinct scopes; no premature order on challenged lot. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
