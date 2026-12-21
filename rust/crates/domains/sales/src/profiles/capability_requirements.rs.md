<!-- Declare presentation and operation capability dependencies; planned design only, no implementation claimed. -->

# Ownership

This file owns Declare presentation and operation capability dependencies.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Discoverable feature cannot authorize mutation

# Integration

~~~text
Configuration and Book scope capabilities
   ↓
Declare presentation and operation capability dependencies
   ↓
Admission UI
~~~

# Scalability

Index or page scoped capability requirements records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for capability requirements; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing capability requirements, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked capability requirements evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified capability requirements state

# Testing

**Proposed; NotRun.** Same operation lacks owner authorization despite profile capability
