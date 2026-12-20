<!-- Represent community workflow defaults; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent community workflow defaults.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Collective profile never confers unilateral approval

# Integration

~~~text
Versioned Book settings and action rules
   ↓
Represent community workflow defaults
   ↓
Community Sales form
~~~

# Scalability

Index or page scoped collective sales records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for collective sales; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing collective sales, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked collective sales evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified collective sales state

# Testing

**Proposed; NotRun.** Community order membership changes still require proof
