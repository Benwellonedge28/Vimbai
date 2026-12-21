<!-- Represent exact monetary offer line basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent exact monetary offer line basis.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Small amount differences aren't rounded away

# Integration

~~~text
Exact prices, quantities and units
   ↓
Represent exact monetary offer line basis
   ↓
Offer read model
~~~

# Scalability

Index or page scoped offer line records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for offer line; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing offer line, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked offer line evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified offer line state

# Testing

**Proposed; NotRun.** Approved 0.01 and 0.02 distinct components remain
