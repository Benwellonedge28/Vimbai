<!-- Accounting configuration accounting calendar scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns accounting calendar response projection and explicit completeness. The pinned owner design declares `src/endpoints/accounting/configuration/accounting_calendar.rs` at line 1368.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Expose calendar edition and date boundaries without inferring closure from the calendar definition.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Accounting configuration accounting calendar scoped read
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

**Proposed; NotRun.** March ends on the configured date but period status has no closure evidence; show both independent conditions.
