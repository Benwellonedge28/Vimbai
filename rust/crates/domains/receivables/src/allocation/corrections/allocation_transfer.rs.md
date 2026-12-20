<!-- Allocation transfer for receivables; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation transfer for receivables. The pinned owner design declares `src/allocation/corrections/allocation_transfer.rs` at line 1012.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Use evidence-linked reverse/apply across explicitly validated scopes; no label-only debtor remapping.

# Integration

~~~text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
Allocation transfer for receivables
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: SP81-10 (NotRun): Observe a broken settlement after prior payment application. Expected: Process linked verified reversal once, reopening exact applicable balance and preserving prior receipt. SP81-12 (NotRun): Restore identical totals but swap two debtor or creditor identifiers. Expected: Reject activation and report association mismatch; original history remains readable. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
