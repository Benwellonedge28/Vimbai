<!-- Set sole-trader terms scaffolding; planned design only, no implementation claimed. -->

# Ownership

This file owns Set sole-trader terms scaffolding.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Profile migration doesn't mutate older approvals

# Integration

~~~text
Scoped profile upgrade proof
   ↓
Set sole-trader terms scaffolding
   ↓
Sales UI
~~~

# Scalability

Index or page scoped sole trader records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for sole trader; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing sole trader, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked sole trader evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified sole trader state

# Testing

**Proposed; NotRun.** Hustle to Sole Trader keeps old order and evidence IDs
