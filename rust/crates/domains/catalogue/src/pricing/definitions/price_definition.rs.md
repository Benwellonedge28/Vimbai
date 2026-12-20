<!-- Version exact approved price definition and amount basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Version exact approved price definition and amount basis.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

A published change cannot overwrite old accepted quote terms

# Integration

~~~text
Price approval and canonical definitions
   ↓
Version exact approved price definition and amount basis
   ↓
Price resolver
~~~

# Scalability

Index or page scoped price definition records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for price definition; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing price definition, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked price definition evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified price definition state

# Testing

**Proposed; NotRun.** R1 remains visible at10 and later R2 at12
