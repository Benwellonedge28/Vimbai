<!-- Bind seller-specific administrative defaults; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind seller-specific administrative defaults.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Mustn't collapse seller partitions or share unrelated customer data

# Integration

~~~text
Merchant configuration and scoped auth
   ↓
Bind seller-specific administrative defaults
   ↓
Seller views
~~~

# Scalability

Index or page scoped small business records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for small business; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing small business, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked small business evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified small business state

# Testing

**Proposed; NotRun.** A six B four separates seller fields
