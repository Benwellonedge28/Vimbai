<!-- Resolve exact Book-scoped supplier and source evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve exact Book-scoped supplier and source evidence.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Same-name supplier never silently substitutes on retry

# Integration

~~~text
Qualified supplier refs
   ↓
Resolve exact Book-scoped supplier and source evidence
   ↓
Purchase intent preparation
~~~

# Scalability

Use the scoped supplier context key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for supplier context and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound supplier context evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale supplier context remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct supplier context qualification tags

# Testing

**Proposed; NotRun.** Equal totals swapped suppliers conflicts
