<!-- Define versioned purchase decision rules as metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns Define versioned purchase decision rules as metadata.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

New rules require current proof on changed terms

# Integration

~~~text
Qualified policy publication
   ↓
Define versioned purchase decision rules as metadata
   ↓
Purchase review
~~~

# Scalability

Use the scoped policy definition key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for policy definition and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound policy definition evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale policy definition remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct policy definition qualification tags

# Testing

**Proposed; NotRun.** Older permission doesn't qualify changed supplier/policy case
