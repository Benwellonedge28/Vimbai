<!-- Resolve exact applicability from scope and effective cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve exact applicability from scope and effective cut.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Ambiguous match should not pick list order

# Integration

~~~text
Versioned policy rules and action scope
   ↓
Resolve exact applicability from scope and effective cut
   ↓
Sales gate
~~~

# Scalability

Index or page scoped applicability records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for applicability; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing applicability, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked applicability evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified applicability state

# Testing

**Proposed; NotRun.** Two ambiguous editions block while preserving authorization status
