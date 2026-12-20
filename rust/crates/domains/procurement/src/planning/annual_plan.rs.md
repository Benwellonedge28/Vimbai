<!-- Pin dated plan at exact reporting period; planned design only, no implementation claimed. -->

# Ownership

This file owns Pin dated plan at exact reporting period.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Annual limits do not imply spending grant

# Integration

~~~text
Authorized plan record and cut
   ↓
Pin dated plan at exact reporting period
   ↓
Budget planning reader
~~~

# Scalability

Use the scoped annual plan key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for annual plan and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound annual plan evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale annual plan remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct annual plan qualification tags

# Testing

**Proposed; NotRun.** Approved demand absent action authorization never issues order
