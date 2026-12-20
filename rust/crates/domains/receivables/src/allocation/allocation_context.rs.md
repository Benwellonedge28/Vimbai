<!-- Allocation context for receivables; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation context for receivables. The pinned owner design declares `src/allocation/allocation_context.rs` at line 985.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Bind debtor, compatible currency and expected capacity revisions at application time.

# Integration

~~~text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
Allocation context for receivables
   ↓
authorized receivable and Accounting consumer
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: SP81-03 (NotRun): Submit parallel USD 30 allocations against one USD 50 receipt. Expected: Admit at most one; 20 remain; never consume receipt twice. SP81-04 (NotRun): Attempt to allocate USD 30 evidence to EUR 30 payable without conversion proof. Expected: Reject mismatch; retain both native positions unchanged. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
