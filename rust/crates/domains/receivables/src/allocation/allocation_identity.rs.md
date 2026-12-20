<!-- allocation identity for receivables; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation identity for receivables. The pinned owner design declares `src/allocation/allocation_identity.rs` at line 984.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Namespace by Book and original operation plus evidence identity; same key changed meaning conflicts.

# Integration

~~~text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
allocation identity for receivables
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

**Proposed; NotRun.** Apply the USD 30 receipt and lose the response after committed application. Expected: Original operation returns same receipt and outstanding 70; no duplicate reduction.
