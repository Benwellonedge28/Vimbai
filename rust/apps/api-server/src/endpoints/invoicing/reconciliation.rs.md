<!-- Invoicing reconciliation scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation response projection and explicit completeness. The pinned owner design declares `src/endpoints/invoicing/reconciliation.rs` at line 1634.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Reconciliation must distinguish an amount match from a currency or cutoff mismatch.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Invoicing reconciliation scoped read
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

**Proposed; NotRun.** Invoice and receipt show the same number in different currencies; report unmatched without inventing conversion.
