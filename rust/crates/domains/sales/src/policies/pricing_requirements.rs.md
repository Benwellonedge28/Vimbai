<!-- Enforce qualified exact prices and explicit discount basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Enforce qualified exact prices and explicit discount basis.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

No floating conversion or missing tax basis defaults

# Integration

~~~text
Approved quote and price proof
   ↓
Enforce qualified exact prices and explicit discount basis
   ↓
Sales entry review
~~~

# Scalability

Index or page scoped pricing requirements records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for pricing requirements; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing pricing requirements, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked pricing requirements evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified pricing requirements state

# Testing

**Proposed; NotRun.** 0.01 plus 0.02 remains exact isolated fixture
