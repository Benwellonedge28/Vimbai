<!-- Catalogue prices scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns prices response projection and explicit completeness. The pinned owner design declares `src/endpoints/catalogue/prices.rs` at line 1916.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Keep price amount, currency, catalogue edition and effective date tied together.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Catalogue prices scoped read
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

**Proposed; NotRun.** Two equal amounts with different currencies or dates remain distinct quotation inputs.
