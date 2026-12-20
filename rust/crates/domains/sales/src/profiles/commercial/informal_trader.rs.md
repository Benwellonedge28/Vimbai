<!-- Enable draft-only offline capture defaults; planned design only, no implementation claimed. -->

# Ownership

This file owns Enable draft-only offline capture defaults.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

No company registration needed for capture, no automatic authority

# Integration

~~~text
Hustle profile and scoped action permissions
   ↓
Enable draft-only offline capture defaults
   ↓
Offline UI
~~~

# Scalability

Index or page scoped informal trader records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for informal trader; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing informal trader, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked informal trader evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified informal trader state

# Testing

**Proposed; NotRun.** Capture draft and keep pending at reconnect without permission
