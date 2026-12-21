<!-- Show scoped customer prerequisites per seller; planned design only, no implementation claimed. -->

# Ownership

This file owns Show scoped customer prerequisites per seller.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Avoid using other seller proof or exposing their customer details

# Integration

~~~text
Authorized customer proof and seller scope
   ↓
Show scoped customer prerequisites per seller
   ↓
Order split guard
~~~

# Scalability

Index or page scoped customer requirements records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for customer requirements; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing customer requirements, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked customer requirements evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified customer requirements state

# Testing

**Proposed; NotRun.** Seller B can't reuse A's evidence
