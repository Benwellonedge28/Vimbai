<!-- Link exact per-quantity or flat basis with its edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Link exact per-quantity or flat basis with its edition.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Same total but changed unit basis not proof

# Integration

~~~text
Qualified quantity and pricing model refs
   ↓
Link exact per-quantity or flat basis with its edition
   ↓
Quote preflight
~~~

# Scalability

Index or page scoped price basis records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for price basis; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing price basis, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked price basis evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified price basis state

# Testing

**Proposed; NotRun.** R2 changed unit basis cannot alter R1
