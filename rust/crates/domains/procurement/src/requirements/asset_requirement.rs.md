<!-- Define required asset class and count for planning; planned design only, no implementation claimed. -->

# Ownership

This file owns Define required asset class and count for planning.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Requested capital goods not recognized assets

# Integration

~~~text
Qualified requirement ref and item classification
   ↓
Define required asset class and count for planning
   ↓
Acquisition planning
~~~

# Scalability

Use the scoped asset requirement key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for asset requirement and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound asset requirement evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale asset requirement remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct asset requirement qualification tags

# Testing

**Proposed; NotRun.** Approved award with no owner receipt never updates assets
