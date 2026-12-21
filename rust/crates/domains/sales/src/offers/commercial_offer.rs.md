<!-- Capture immutable offered commercial terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Capture immutable offered commercial terms.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Issued successor cannot reprice accepted earlier terms

# Integration

~~~text
Authorized Sales offer evidence
   ↓
Capture immutable offered commercial terms
   ↓
Offer history
~~~

# Scalability

Index or page scoped commercial offer records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for commercial offer; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing commercial offer, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked commercial offer evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified commercial offer state

# Testing

**Proposed; NotRun.** Accepted USD40 V1 remains after USD45 V2
