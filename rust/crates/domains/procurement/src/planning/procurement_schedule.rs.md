<!-- Record proposed fulfillment timeline versus actual facts; planned design only, no implementation claimed. -->

# Ownership

This file owns Record proposed fulfillment timeline versus actual facts.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Schedule cannot count as confirmed supplier receipt

# Integration

~~~text
Qualified schedules and later warehouse facts
   ↓
Record proposed fulfillment timeline versus actual facts
   ↓
Performance review
~~~

# Scalability

Use the scoped procurement schedule key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for procurement schedule and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound procurement schedule evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale procurement schedule remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct procurement schedule qualification tags

# Testing

**Proposed; NotRun.** Ten planned dispatches and seven observed receipts stay separate
