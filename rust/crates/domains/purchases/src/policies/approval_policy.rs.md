<!-- Specify approval posture per action and revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Specify approval posture per action and revision.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Same numeric total does not make revision identical

# Integration

~~~text
Approved policy and semantic proof
   ↓
Specify approval posture per action and revision
   ↓
Purchase admission
~~~

# Scalability

Use the scoped approval policy key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for approval policy and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound approval policy evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale approval policy remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct approval policy qualification tags

# Testing

**Proposed; NotRun.** R1 and R2 different vendor same price blocks old proof
