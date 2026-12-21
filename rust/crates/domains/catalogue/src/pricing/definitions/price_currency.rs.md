<!-- Carry explicit price amount currency; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry explicit price amount currency.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Different currency results unqualified without independent evidence

# Integration

~~~text
Common currency and price edition
   ↓
Carry explicit price amount currency
   ↓
Price reader
~~~

# Scalability

Index or page scoped price currency records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for price currency; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing price currency, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked price currency evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified price currency state

# Testing

**Proposed; NotRun.** Same amount but alternate currency does not match accepted quote
