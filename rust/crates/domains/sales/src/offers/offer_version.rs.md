<!-- Maintain versioned offer terms independent of order status; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain versioned offer terms independent of order status.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

New offer revision doesn't invalidate qualifying old acceptance by itself

# Integration

~~~text
Published offer edition and buyer acceptance policy
   ↓
Maintain versioned offer terms independent of order status
   ↓
Offer conversion
~~~

# Scalability

Index or page scoped offer version records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for offer version; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing offer version, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked offer version evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified offer version state

# Testing

**Proposed; NotRun.** Still-valid V1 accepted after V2 issued
