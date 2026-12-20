<!-- Bind exact approval action and revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact approval action and revision.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

R1 quantity and price proof does not qualify changed R2

# Integration

~~~text
Workflow and Access Control proof
   ↓
Bind exact approval action and revision
   ↓
Procurement admission
~~~

# Scalability

Use the scoped authority context key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for authority context and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound authority context evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale authority context remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct authority context qualification tags

# Testing

**Proposed; NotRun.** R2 changes price and stale approval rejected before effects
