<!-- Resolve versioned rules without permissing ambiguities; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve versioned rules without permissing ambiguities.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Unknown applicable rule stays unresolved

# Integration

~~~text
Policy resolver and edition facts
   ↓
Resolve versioned rules without permissing ambiguities
   ↓
Admission preflight
~~~

# Scalability

Index or page scoped resolution records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for resolution; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing resolution, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked resolution evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified resolution state

# Testing

**Proposed; NotRun.** Unbound Hustle profile cannot default to Company rule
