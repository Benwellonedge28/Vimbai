<!-- Resolve mandatory facts by order action and revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve mandatory facts by order action and revision.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

A prior revision proof cannot persist after semantic changes

# Integration

~~~text
Order terms and decision evidence
   ↓
Resolve mandatory facts by order action and revision
   ↓
Order acceptance
~~~

# Scalability

Index or page scoped order requirements records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for order requirements; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing order requirements, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked order requirements evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified order requirements state

# Testing

**Proposed; NotRun.** Change four to five, force fresh proof
