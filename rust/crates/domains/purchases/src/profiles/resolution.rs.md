<!-- Choose uniquely qualified profile edition at cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Choose uniquely qualified profile edition at cut.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

No fallback selection by supplier display name

# Integration

~~~text
Qualified profile and exact Book key
   ↓
Choose uniquely qualified profile edition at cut
   ↓
Purchase policy resolver
~~~

# Scalability

Use the scoped resolution key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for resolution and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound resolution evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale resolution remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct resolution qualification tags

# Testing

**Proposed; NotRun.** One profile expires, unresolved does not route to another Book
