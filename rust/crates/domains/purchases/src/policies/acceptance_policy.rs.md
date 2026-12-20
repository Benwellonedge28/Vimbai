<!-- Require buyer acceptance evidence before qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns Require buyer acceptance evidence before qualification.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Held item does not qualify by quantity alone

# Integration

~~~text
Inspection evidence and approved policy
   ↓
Require buyer acceptance evidence before qualification
   ↓
Purchase projection
~~~

# Scalability

Use the scoped acceptance policy key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for acceptance policy and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound acceptance policy evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale acceptance policy remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct acceptance policy qualification tags

# Testing

**Proposed; NotRun.** Replay nine accepted and one held without increment
