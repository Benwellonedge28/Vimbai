<!-- Represent individually identified demand lines; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent individually identified demand lines.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Line presence not allocation or acquisition

# Integration

~~~text
Requirement owner and Common quantity
   ↓
Represent individually identified demand lines
   ↓
Plan builder
~~~

# Scalability

Use the scoped requirement line key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for requirement line and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound requirement line evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale requirement line remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct requirement line qualification tags

# Testing

**Proposed; NotRun.** Demand lines retain IDs and produce no stock
