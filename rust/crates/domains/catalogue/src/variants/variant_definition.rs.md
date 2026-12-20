<!-- Keep versioned variants linked to exact offering definitions; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep versioned variants linked to exact offering definitions.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Alias or label cannot substitute exact variant identity

# Integration

~~~text
Qualified variant registry
   ↓
Keep versioned variants linked to exact offering definitions
   ↓
Bundle resolver
~~~

# Scalability

Index or page scoped variant definition records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for variant definition; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing variant definition, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked variant definition evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified variant definition state

# Testing

**Proposed; NotRun.** Two components resolve exact refs and reject cyclic composition
