<!-- Represent exact Money amount and scale; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent exact Money amount and scale.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Current amount cannot replace frozen accepted amount

# Integration

~~~text
Common Money and qualified price source
   ↓
Represent exact Money amount and scale
   ↓
Quoted price views
~~~

# Scalability

Index or page scoped price amount records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for price amount; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing price amount, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked price amount evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified price amount state

# Testing

**Proposed; NotRun.** USD10 accepted at R1 remains10 at later cut
