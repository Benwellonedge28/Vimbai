<!-- Carry qualified actor scope independently from owner outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry qualified actor scope independently from owner outcome.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Authorized user does not prove posting

# Integration

~~~text
Current grant and scope
   ↓
Carry qualified actor scope independently from owner outcome
   ↓
Purchase confirmation
~~~

# Scalability

Use the scoped actor key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for actor and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound actor evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale actor remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct actor qualification tags

# Testing

**Proposed; NotRun.** Local approval and unknown journal outcome remain distinct
