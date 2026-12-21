<!-- Describe Book-specific defaults without ownership changes; planned design only, no implementation claimed. -->

# Ownership

This file owns Describe Book-specific defaults without ownership changes.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Profile cannot grant new supplier approval

# Integration

~~~text
Profile definition and Book scope
   ↓
Describe Book-specific defaults without ownership changes
   ↓
Purchase configuration
~~~

# Scalability

Use the scoped definition key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for definition and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound definition evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale definition remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct definition qualification tags

# Testing

**Proposed; NotRun.** Hustle switch preserves supplier records but no new permissions
