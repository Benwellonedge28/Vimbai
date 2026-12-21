<!-- Bind exact quotation context and cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact quotation context and cutoff.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

A changed context can't reprice accepted quote

# Integration

~~~text
Qualified scope and price-list/offer editions
   ↓
Bind exact quotation context and cutoff
   ↓
Pricing lookup
~~~

# Scalability

Index or page scoped price context records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for price context; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing price context, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked price context evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified price context state

# Testing

**Proposed; NotRun.** Current context requests12 while accepted quote still10
