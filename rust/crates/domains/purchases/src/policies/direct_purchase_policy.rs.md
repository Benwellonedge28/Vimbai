<!-- Declare evidence requirements for direct acquisitions; planned design only, no implementation claimed. -->

# Ownership

This file owns Declare evidence requirements for direct acquisitions.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Direct flow cannot treat supplier dispatch as buyer acceptance

# Integration

~~~text
Direct acquisition policy and scoped observations
   ↓
Declare evidence requirements for direct acquisitions
   ↓
Eligibility qualification
~~~

# Scalability

Use the scoped direct purchase policy key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for direct purchase policy and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound direct purchase policy evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale direct purchase policy remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct direct purchase policy qualification tags

# Testing

**Proposed; NotRun.** Ten received and nine accepted follow independent gates
