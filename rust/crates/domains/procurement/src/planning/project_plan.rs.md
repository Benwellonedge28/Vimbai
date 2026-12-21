<!-- Bind procurement plan to exact project identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind procurement plan to exact project identity.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Plan evidence does not imply recognized stock or payable

# Integration

~~~text
Project owner ref and scope
   ↓
Bind procurement plan to exact project identity
   ↓
Portfolio view
~~~

# Scalability

Use the scoped project plan key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for project plan and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound project plan evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale project plan remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct project plan qualification tags

# Testing

**Proposed; NotRun.** Project reservation and award without receipt stays pending
