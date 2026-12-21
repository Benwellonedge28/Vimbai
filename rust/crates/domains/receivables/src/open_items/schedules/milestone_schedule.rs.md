<!-- Milestone Schedule; planned design only, no implementation claimed. -->

# Ownership

This file owns milestone schedule for receivables. The pinned owner design declares `src/open_items/schedules/milestone_schedule.rs` at line 810.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Bind recognized due criteria and exact milestone eligibility; proposed dates are not admitted due.

# Integration

~~~text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
Milestone Schedule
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

**Proposed; NotRun.** Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.
