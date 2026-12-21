<!-- Track exact applicability interval for price edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Track exact applicability interval for price edition.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Future publication not active before effective cutoff

# Integration

~~~text
Approved price version and trusted dates
   ↓
Track exact applicability interval for price edition
   ↓
Scoped resolver
~~~

# Scalability

Index or page scoped effective period records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for effective period; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing effective period, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked effective period evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified effective period state

# Testing

**Proposed; NotRun.** R1 matched before R2 cutoff, no rewrite
