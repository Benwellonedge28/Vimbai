<!-- Create explicit rollover successor revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Create explicit rollover successor revision.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Fresh horizon must not rewrite earlier approval or plan

# Integration

~~~text
Prior planning version and newly qualified period
   ↓
Create explicit rollover successor revision
   ↓
Procurement planner
~~~

# Scalability

Use the scoped rolling plan key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for rolling plan and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound rolling plan evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale rolling plan remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct rolling plan qualification tags

# Testing

**Proposed; NotRun.** Existing R1 approval not applicable to R2 amended plan
