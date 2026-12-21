<!-- Capture purchasing organization edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Capture purchasing organization edition.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Organization substitution changes exact intent

# Integration

~~~text
Qualified organization and Book scope
   ↓
Capture purchasing organization edition
   ↓
Approval admission
~~~

# Scalability

Use the scoped organisation key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for organisation and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound organisation evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale organisation remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct organisation qualification tags

# Testing

**Proposed; NotRun.** Approval to buyer org V1 cannot admit V2 changed org
