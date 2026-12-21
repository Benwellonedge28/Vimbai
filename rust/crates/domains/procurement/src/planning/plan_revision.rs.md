<!-- Preserve original procurement plan approval lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve original procurement plan approval lineage.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Stale approval cannot be carried to changed price terms

# Integration

~~~text
Expected revision and approved amended intent
   ↓
Preserve original procurement plan approval lineage
   ↓
Review and change history
~~~

# Scalability

Use the scoped plan revision key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for plan revision and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound plan revision evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale plan revision remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct plan revision qualification tags

# Testing

**Proposed; NotRun.** R1 approval does not authorize new price R2
