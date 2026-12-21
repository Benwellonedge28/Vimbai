<!-- Validate purchasing organization ref against Book; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate purchasing organization ref against Book.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Parent organization context cannot authorize altered order revisions

# Integration

~~~text
Organization registry plus Book binding
   ↓
Validate purchasing organization ref against Book
   ↓
Order proof validation
~~~

# Scalability

Use the scoped organisation context key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for organisation context and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound organisation context evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale organisation context remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct organisation context qualification tags

# Testing

**Proposed; NotRun.** R1 bound to old organization does not qualify alternate organization R2
