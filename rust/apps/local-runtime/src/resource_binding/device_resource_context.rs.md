<!-- Resource binding device resource context scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns device resource context response projection and explicit completeness. The pinned owner design declares `src/resource_binding/device_resource_context.rs` at line 1574.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Preserve sampled resource metrics separately from configured context descriptors.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Resource binding device resource context scoped read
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

**Proposed; NotRun.** A configured memory budget and a missing actual sample cannot be converted into observed usage zero.
