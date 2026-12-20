<!-- Represent exact variance tolerance per dimension; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent exact variance tolerance per dimension.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Tolerance never repairs identity, currency or unit mismatch

# Integration

~~~text
Qualified policy and compared bill
   ↓
Represent exact variance tolerance per dimension
   ↓
Exception review
~~~

# Scalability

Use the scoped tolerance policy key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for tolerance policy and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound tolerance policy evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale tolerance policy remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct tolerance policy qualification tags

# Testing

**Proposed; NotRun.** Equal total wrong supplier fails despite within tolerance
