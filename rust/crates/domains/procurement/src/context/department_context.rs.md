<!-- Track named department of demand; planned design only, no implementation claimed. -->

# Ownership

This file owns Track named department of demand.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Department attribution isn't active budget or order authority

# Integration

~~~text
Qualified department view
   ↓
Track named department of demand
   ↓
Requisition planner
~~~

# Scalability

Use the scoped department context key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for department context and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound department context evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale department context remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct department context qualification tags

# Testing

**Proposed; NotRun.** Internal department changes never create orders by themselves
