<!-- Frame profile-specific customer and evidence defaults; planned design only, no implementation claimed. -->

# Ownership

This file owns Frame profile-specific customer and evidence defaults.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Configuration cannot alter commercial proof semantics

# Integration

~~~text
Published profile edition
   ↓
Frame profile-specific customer and evidence defaults
   ↓
Sales setup
~~~

# Scalability

Index or page scoped configuration records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for configuration; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing configuration, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked configuration evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified configuration state

# Testing

**Proposed; NotRun.** Changing default doesn't make stale approval valid
