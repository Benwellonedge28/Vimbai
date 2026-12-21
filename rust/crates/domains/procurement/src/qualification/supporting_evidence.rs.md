<!-- Qualify evidence identity across supplier migration; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify evidence identity across supplier migration.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Same totals and document count not enough for exact provenance

# Integration

~~~text
Original qualified issuer and source refs
   ↓
Qualify evidence identity across supplier migration
   ↓
Qualification review
~~~

# Scalability

Use the scoped supporting evidence key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for supporting evidence and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound supporting evidence evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale supporting evidence remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct supporting evidence qualification tags

# Testing

**Proposed; NotRun.** Same amount with swapped vendor invalidates migration
