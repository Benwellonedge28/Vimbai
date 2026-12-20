<!-- Partial allocation for receivables; planned design only, no implementation claimed. -->

# Ownership

This file owns partial allocation for receivables. The pinned owner design declares `src/allocation/processing/partial_allocation.rs` at line 1003.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Preserve remaining invoice and receipt separately; confirmed receipt alone retains whole outstanding.

# Integration

~~~text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
Partial allocation for receivables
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: SP81-01 (NotRun): Record a USD 100 invoice, then a verified but unapplied USD 30 receipt. Expected: Invoice remains due 100; unapplied capacity is 30; no posting inferred. SP81-02 (NotRun): Apply the USD 30 receipt and lose the response after committed application. Expected: Original operation returns same receipt and outstanding 70; no duplicate reduction. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
