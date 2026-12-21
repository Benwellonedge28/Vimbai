<!-- Accounting reconciliation receivable reconciliation scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns receivable reconciliation response projection and explicit completeness. The pinned owner design declares `src/endpoints/accounting/reconciliation/receivable_reconciliation.rs` at line 1336.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Do not offset balances across customers even when totals agree at the same cutoff.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Accounting reconciliation receivable reconciliation scoped read
   ↓
API reader and proposed qualification fixture
~~~

# Scalability

Bound response work and retain a scoped continuation when applicable.

# Determinism

Freeze scope, observation cutoff and source edition for the isolated comparison.

# Resource safety

Use local synthetic records and safe Rust; route no writes or external effects.

# Errors

Distinguish unsupported, missing evidence, incomplete, and observed state.

# Serialization

Carry stable scoped references, source edition and explicit result status; preserve exact values when present.

# Testing

**Proposed; NotRun.** One customer is 10 over and another 10 under relative to their records; expose the two mismatches.
