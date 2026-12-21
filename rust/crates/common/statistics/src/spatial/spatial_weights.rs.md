<!-- Spatial weights scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the spatial weights contract for Statistics `spatial`. The pinned owner design declares `src/spatial/spatial_weights.rs` at line 1238.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Version adjacency and normalization without private link reconstruction. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Authorized coarse aggregate administrative data
   ↓
Spatial weights scoped evidence
   ↓
Descriptive geographic statistics
~~~

# Scalability

No semantic limit is imposed on legitimate spatial data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by snapshot revision, original partition ID and declared stable merge tree. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded streaming/parallel work and make approximation and stopped states visible; maintain original partition outcome identity.

# Errors

Use typed DuplicatePartition / IncompatibleSketch / IncompleteCoverage / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `zone_ref`, `weights`, `measure`, `scope`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Three landmarks with explicit connections A–B and B–C produce a matrix indexed by stable IDs. Reorder inputs and confirm edge alignment does not change; missing C's weight row remains incomplete.
