<!-- Pin actual policy used by approval; planned design only, no implementation claimed. -->

# Ownership

This file owns Pin actual policy used by approval.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Later edit cannot rewrite prior evidence

# Integration

~~~text
Qualified rule and evidence timestamp
   ↓
Pin actual policy used by approval
   ↓
Approval review
~~~

# Scalability

Use the scoped effective policy key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for effective policy and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound effective policy evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale effective policy remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct effective policy qualification tags

# Testing

**Proposed; NotRun.** Old V1 remains readable after V2 terms
