<!-- Bind qualified pricing and dimensional currency; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind qualified pricing and dimensional currency.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Same numeric amount different currencies is not a match

# Integration

~~~text
Common Money and approved terms
   ↓
Bind qualified pricing and dimensional currency
   ↓
Exact discrepancy review
~~~

# Scalability

Use the scoped currency context key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for currency context and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound currency context evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale currency context remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct currency context qualification tags

# Testing

**Proposed; NotRun.** USD25 with wrong currency not accepted
