<!-- Record provenance of declared jurisdiction metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns Record provenance of declared jurisdiction metadata.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Changed context cannot reuse approval on old terms

# Integration

~~~text
Qualified scope registry
   ↓
Record provenance of declared jurisdiction metadata
   ↓
Approval lookup
~~~

# Scalability

Use the scoped jurisdiction key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for jurisdiction and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound jurisdiction evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale jurisdiction remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct jurisdiction qualification tags

# Testing

**Proposed; NotRun.** R1 grant not carried into V2 changed input
