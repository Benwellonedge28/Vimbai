<!-- Record demand ordering metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns Record demand ordering metadata.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Priority is neither permission nor allocation

# Integration

~~~text
Scoped approved demand policy
   ↓
Record demand ordering metadata
   ↓
Queue projection
~~~

# Scalability

Use the scoped priority key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for priority and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound priority evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale priority remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct priority qualification tags

# Testing

**Proposed; NotRun.** Urgent approved demand without purchasing authority stays demand
