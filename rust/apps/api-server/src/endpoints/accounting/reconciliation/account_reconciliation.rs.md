<!-- Accounting reconciliation account reconciliation scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns account reconciliation response projection and explicit completeness. The pinned owner design declares `src/endpoints/accounting/reconciliation/account_reconciliation.rs` at line 1335.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Retain source-side and ledger-side totals plus a documented cutoff in reconciliation display.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Accounting reconciliation account reconciliation scoped read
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

**Proposed; NotRun.** Two balances equal 100 but refer to different dates; do not mark them reconciled.
