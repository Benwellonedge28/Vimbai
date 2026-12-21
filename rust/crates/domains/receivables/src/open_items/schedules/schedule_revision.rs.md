<!-- Schedule revision for receivables; planned design only, no implementation claimed. -->

# Ownership

This file owns schedule revision for receivables. The pinned owner design declares `src/open_items/schedules/schedule_revision.rs` at line 813.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Append effective approved revision without rewriting historical ageing or confirmed balance.

# Integration

~~~text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
Schedule revision for receivables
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: SP81-10 (NotRun): Observe a broken settlement after prior payment application. Expected: Process linked verified reversal once, reopening exact applicable balance and preserving prior receipt. SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
