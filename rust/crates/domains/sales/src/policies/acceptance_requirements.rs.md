<!-- Pin exact milestone basis for billing qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns Pin exact milestone basis for billing qualification.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Delivery quantity doesn't qualify unaccepted portions

# Integration

~~~text
Buyer acceptance and terms revisions
   ↓
Pin exact milestone basis for billing qualification
   ↓
Project billing review
~~~

# Scalability

Index or page scoped acceptance requirements records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for acceptance requirements; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing acceptance requirements, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked acceptance requirements evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified acceptance requirements state

# Testing

**Proposed; NotRun.** Ten delivered eight approved only eight eligible
