<!-- Transport network terminals scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns terminals response projection and explicit completeness. The pinned owner design declares `src/endpoints/transport/network/terminals.rs` at line 2084.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Retain terminal scope, service revision and observation coverage.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Transport network terminals scoped read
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

**Proposed; NotRun.** A terminal is listed but has no observations for the requested window; do not report it operating.
