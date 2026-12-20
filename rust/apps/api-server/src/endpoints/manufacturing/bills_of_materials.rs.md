<!-- Manufacturing bills of materials scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns bills of materials response projection and explicit completeness. The pinned owner design declares `src/endpoints/manufacturing/bills_of_materials.rs` at line 2043.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Read BOM version and unit of measure without implying consumption.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Manufacturing bills of materials scoped read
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

**Proposed; NotRun.** Version A needs 2 units and version B 3; historical work order remains associated with version A.
