<!-- Validate exact Book of purchase references; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate exact Book of purchase references.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Same supplier labels in two Books don't merge records

# Integration

~~~text
Book login scope and qualified purchase refs
   ↓
Validate exact Book of purchase references
   ↓
Purchases preflight
~~~

# Scalability

Use the scoped book key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for book and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound book evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale book remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct book qualification tags

# Testing

**Proposed; NotRun.** Two Market Supply entries with same invoice number remain distinct
