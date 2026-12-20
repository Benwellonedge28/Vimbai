<!-- Index approved rule editions and previous refs; planned design only, no implementation claimed. -->

# Ownership

This file owns Index approved rule editions and previous refs.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

A draft policy never overrides active edition

# Integration

~~~text
Approved edition records
   ↓
Index approved rule editions and previous refs
   ↓
Policy binding
~~~

# Scalability

Use the scoped policy registry key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for policy registry and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound policy registry evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale policy registry remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct policy registry qualification tags

# Testing

**Proposed; NotRun.** Unpublished revision does not authorize changed purchase
