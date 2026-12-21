<!-- unallocated receipt for receivables; planned design only, no implementation claimed. -->

# Ownership

This file owns unallocated receipt for receivables. The pinned owner design declares `src/allocation/processing/unallocated_receipt.rs` at line 1007.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Track verified amount not yet assigned and unqualified amount separately.

# Integration

~~~text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
unallocated receipt for receivables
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

**Proposed; NotRun.** Record a USD 100 invoice, then a verified but unapplied USD 30 receipt. Expected: Invoice remains due 100; unapplied capacity is 30; no posting inferred.
