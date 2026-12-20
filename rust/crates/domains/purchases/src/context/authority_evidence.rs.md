<!-- Bind exact proof to supplier and price revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact proof to supplier and price revision.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

No replay of V1 approval on modified V2

# Integration

~~~text
Qualified Workflow decision and exact terms digest
   ↓
Bind exact proof to supplier and price revision
   ↓
Purchase write admission
~~~

# Scalability

Use the scoped authority evidence key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for authority evidence and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound authority evidence evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale authority evidence remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct authority evidence qualification tags

# Testing

**Proposed; NotRun.** Change supplier and refuse old approval
