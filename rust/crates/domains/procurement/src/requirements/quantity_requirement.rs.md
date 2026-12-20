<!-- Keep desired quantities separate from reserved capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep desired quantities separate from reserved capacity.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

No concurrent claim can reuse a qualified reserve

# Integration

~~~text
Qualified demand and agreement capacity refs
   ↓
Keep desired quantities separate from reserved capacity
   ↓
Calloff proposal
~~~

# Scalability

Use the scoped quantity requirement key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for quantity requirement and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound quantity requirement evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale quantity requirement remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct quantity requirement qualification tags

# Testing

**Proposed; NotRun.** Two eight unit requests against twelve may not both reserve
