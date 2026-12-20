<!-- Invoicing quotations scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns quotations response projection and explicit completeness. The pinned owner design declares `src/endpoints/invoicing/quotations.rs` at line 1625.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

A quotation read reports validity edition and estimate basis without implying an accepted order.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Invoicing quotations scoped read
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

**Proposed; NotRun.** A quote remains valid through its recorded date but no order exists; report quote only.
