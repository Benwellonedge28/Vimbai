<!-- Qualify exact named quantity basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify exact named quantity basis.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Wrong unit can't use same numeric price

# Integration

~~~text
Common units and qualified unit-price definition
   ↓
Qualify exact named quantity basis
   ↓
Quote resolver
~~~

# Scalability

Index or page scoped per unit records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for per unit; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing per unit, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked per unit evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified per unit state

# Testing

**Proposed; NotRun.** Changed five per kg not substitute same numerals per item
