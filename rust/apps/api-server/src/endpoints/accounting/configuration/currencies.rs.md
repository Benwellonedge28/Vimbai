<!-- Accounting configuration currencies scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns currencies response projection and explicit completeness. The pinned owner design declares `src/endpoints/accounting/configuration/currencies.rs` at line 1365.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Separate configured currency support from rates and balances actually observed.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Accounting configuration currencies scoped read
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

**Proposed; NotRun.** A currency is eligible in configuration while no balances or rates exist, so list support only.
