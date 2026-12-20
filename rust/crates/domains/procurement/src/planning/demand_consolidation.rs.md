<!-- Consolidate planning contributions without losing lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns Consolidate planning contributions without losing lineage.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Do not aggregate across incompatible scopes or turn totals into authority

# Integration

~~~text
Demand records and typed quantities
   ↓
Consolidate planning contributions without losing lineage
   ↓
Plan projection
~~~

# Scalability

Use the scoped demand consolidation key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for demand consolidation and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound demand consolidation evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale demand consolidation remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct demand consolidation qualification tags

# Testing

**Proposed; NotRun.** Twelve consolidated still create no order
