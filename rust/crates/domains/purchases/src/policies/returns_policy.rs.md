<!-- Define return eligibility bounds and evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Define return eligibility bounds and evidence.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Return, credit and refund are independent outcomes

# Integration

~~~text
Original acquisition and qualified return evidence
   ↓
Define return eligibility bounds and evidence
   ↓
Returns review
~~~

# Scalability

Use the scoped returns policy key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for returns policy and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound returns policy evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale returns policy remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct returns policy qualification tags

# Testing

**Proposed; NotRun.** Two allowed one received one credited no refund proof
