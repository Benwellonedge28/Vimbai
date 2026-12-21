<!-- Assemble exact demand request scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Assemble exact demand request scope.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Complete context does not confer decision authority

# Integration

~~~text
Book, organization and requirement refs
   ↓
Assemble exact demand request scope
   ↓
Procurement intake
~~~

# Scalability

Use the scoped procurement context key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for procurement context and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound procurement context evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale procurement context remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct procurement context qualification tags

# Testing

**Proposed; NotRun.** Complete twelve-item requirement without permission stays approved demand
