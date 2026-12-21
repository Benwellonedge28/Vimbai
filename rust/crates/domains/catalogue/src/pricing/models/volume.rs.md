<!-- Track scoped volume-tier selection facts; planned design only, no implementation claimed. -->

# Ownership

This file owns Track scoped volume-tier selection facts.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Later larger basket does not mutate accepted quote volume measure

# Integration

~~~text
Approved tier edition and exact volume
   ↓
Track scoped volume-tier selection facts
   ↓
Quote basis reader
~~~

# Scalability

Index or page scoped volume records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for volume; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing volume, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked volume evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified volume state

# Testing

**Proposed; NotRun.** R1 quote valued10 unchanged after catalogue tier12
