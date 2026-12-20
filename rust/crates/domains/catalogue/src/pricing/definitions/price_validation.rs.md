<!-- Validate currency, scope and stable amount metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate currency, scope and stable amount metadata.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Unknown price conditions do not silently default

# Integration

~~~text
Price definition and exact governing scope
   ↓
Validate currency, scope and stable amount metadata
   ↓
Publication preflight
~~~

# Scalability

Index or page scoped price validation records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for price validation; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing price validation, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked price validation evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified price validation state

# Testing

**Proposed; NotRun.** Reject unknown R2 currency without touching R1
