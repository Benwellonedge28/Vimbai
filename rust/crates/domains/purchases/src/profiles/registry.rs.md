<!-- Resolve exact profile binding by scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve exact profile binding by scope.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Same names not cross-Book profile inheritance

# Integration

~~~text
Scoped profile registry and candidate binding
   ↓
Resolve exact profile binding by scope
   ↓
Profile discovery
~~~

# Scalability

Use the scoped registry key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for registry and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound registry evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale registry remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct registry qualification tags

# Testing

**Proposed; NotRun.** Company Book never inherits Hustle approved supplier
