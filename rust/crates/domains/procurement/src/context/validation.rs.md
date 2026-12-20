<!-- Check supplied context against authoritative scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Check supplied context against authoritative scope.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Scope or revision conflict precedes quantity/price comparison

# Integration

~~~text
Qualified scope and context envelope
   ↓
Check supplied context against authoritative scope
   ↓
Admission
~~~

# Scalability

Use the scoped validation key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for validation and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound validation evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale validation remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct validation qualification tags

# Testing

**Proposed; NotRun.** R1 approval and wrong scope rejected before reservation
