<!-- Separate fulfilled, delivered and accepted qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate fulfilled, delivered and accepted qualification.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Warehouse dispatch alone not acceptance

# Integration

~~~text
Warehouse and buyer observations
   ↓
Separate fulfilled, delivered and accepted qualification
   ↓
Fulfilment qualification
~~~

# Scalability

Index or page scoped fulfilment requirements records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for fulfilment requirements; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing fulfilment requirements, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked fulfilment requirements evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified fulfilment requirements state

# Testing

**Proposed; NotRun.** Eight dispatch seven delivered six accepted don't merge
