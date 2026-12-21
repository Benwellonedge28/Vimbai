<!-- Keep demand record and its approval distinct from purchase; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep demand record and its approval distinct from purchase.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Requirement approval cannot mint orders

# Integration

~~~text
Requester and authorized demand decision
   ↓
Keep demand record and its approval distinct from purchase
   ↓
Procurement planning
~~~

# Scalability

Use the scoped requirement key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for requirement and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound requirement evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale requirement remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct requirement qualification tags

# Testing

**Proposed; NotRun.** Approved need12 and no purchase authority has no order
