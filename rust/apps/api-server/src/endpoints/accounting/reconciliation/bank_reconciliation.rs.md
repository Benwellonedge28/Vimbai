<!-- Accounting reconciliation bank reconciliation scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns bank reconciliation response projection and explicit completeness. The pinned owner design declares `src/endpoints/accounting/reconciliation/bank_reconciliation.rs` at line 1334.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

A tentative match and an accepted clearing event remain separately observed.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Accounting reconciliation bank reconciliation scoped read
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

**Proposed; NotRun.** A transaction appears as a possible match in the bank file but lacks confirmation; no cleared status is displayed.
