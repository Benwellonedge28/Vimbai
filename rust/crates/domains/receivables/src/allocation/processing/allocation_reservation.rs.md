<!-- allocation reservation for receivables; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation reservation for receivables. The pinned owner design declares `src/allocation/processing/allocation_reservation.rs` at line 1005.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Reserve once under exact expected receipt and item revision; not a committed application.

# Integration

~~~text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
allocation reservation for receivables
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

**Proposed; NotRun.** Submit parallel USD 30 allocations against one USD 50 receipt. Expected: Admit at most one; 20 remain; never consume receipt twice.
