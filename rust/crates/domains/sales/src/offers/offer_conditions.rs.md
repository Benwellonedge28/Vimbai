<!-- Bind requirements to exact eligible offer version; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind requirements to exact eligible offer version.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Old approval for changed conditional quantity cannot qualify

# Integration

~~~text
Issued offer and current required condition proofs
   ↓
Bind requirements to exact eligible offer version
   ↓
Offer admission
~~~

# Scalability

Index or page scoped offer conditions records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for offer conditions; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing offer conditions, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked offer conditions evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified offer conditions state

# Testing

**Proposed; NotRun.** Four-unit approval invalid for five
