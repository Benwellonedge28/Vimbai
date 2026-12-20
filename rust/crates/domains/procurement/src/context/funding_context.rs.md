<!-- Protect funding evidence scope and freshness; planned design only, no implementation claimed. -->

# Ownership

This file owns Protect funding evidence scope and freshness.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Reservation proof isn't stock or payable proof

# Integration

~~~text
Budgeting and funding observations
   ↓
Protect funding evidence scope and freshness
   ↓
Procurement order evidence checklist
~~~

# Scalability

Use the scoped funding context key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for funding context and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound funding context evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale funding context remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct funding context qualification tags

# Testing

**Proposed; NotRun.** Reserved twelve units without acceptance no recorded liability
