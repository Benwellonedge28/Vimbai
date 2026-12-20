<!-- Represent immutable selected variant set; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent immutable selected variant set.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Equal component count doesn't establish identical choices

# Integration

~~~text
Approved value choices and graph edition
   ↓
Represent immutable selected variant set
   ↓
Catalogue versioning
~~~

# Scalability

Index or page scoped variant combination records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for variant combination; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing variant combination, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked variant combination evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified variant combination state

# Testing

**Proposed; NotRun.** Cyclic combination cannot activate even with valid counts
