<!-- Allocation commit for receivables; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation commit for receivables. The pinned owner design declares `src/allocation/processing/allocation_commit.rs` at line 1006.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Store evidence consumption, residuals and durable outcome in one capability-checked commit.

# Integration

~~~text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
Allocation commit for receivables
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: SP81-02 (NotRun): Apply the USD 30 receipt and lose the response after committed application. Expected: Original operation returns same receipt and outstanding 70; no duplicate reduction. SP81-03 (NotRun): Submit parallel USD 30 allocations against one USD 50 receipt. Expected: Admit at most one; 20 remain; never consume receipt twice. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
