<!-- Bind project restrictions and exact identified project; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind project restrictions and exact identified project.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Project funding association does not imply accepted receipt

# Integration

~~~text
Project identity and scope
   ↓
Bind project restrictions and exact identified project
   ↓
Project procurement review
~~~

# Scalability

Use the scoped project context key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for project context and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound project context evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale project context remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct project context qualification tags

# Testing

**Proposed; NotRun.** Approved reservation with no project stock receipt stays open
