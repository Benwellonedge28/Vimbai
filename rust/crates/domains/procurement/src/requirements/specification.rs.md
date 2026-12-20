<!-- Link approved demand specification versions; planned design only, no implementation claimed. -->

# Ownership

This file owns Link approved demand specification versions.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Specification issue cannot grant order authority

# Integration

~~~text
Scope-qualified demand spec
   ↓
Link approved demand specification versions
   ↓
Requisition matching
~~~

# Scalability

Use the scoped specification key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for specification and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound specification evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale specification remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct specification qualification tags

# Testing

**Proposed; NotRun.** Approved item spec identified but ordering remains unauthorized
