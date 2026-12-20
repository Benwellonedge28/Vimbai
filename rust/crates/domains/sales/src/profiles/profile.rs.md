<!-- Define Sales profiles as scoped defaults; planned design only, no implementation claimed. -->

# Ownership

This file owns Define Sales profiles as scoped defaults.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Profile descriptor not an action grant

# Integration

~~~text
Authorized configuration
   ↓
Define Sales profiles as scoped defaults
   ↓
Sales context
~~~

# Scalability

Index or page scoped profile records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for profile; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing profile, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked profile evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified profile state

# Testing

**Proposed; NotRun.** Six Books share canonical order identity semantics
