<!-- Bind exact governing policy ref to an order decision; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact governing policy ref to an order decision.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Reference missing or foreign Book cannot satisfy guard

# Integration

~~~text
Scoped policy owner record
   ↓
Bind exact governing policy ref to an order decision
   ↓
Sales admission
~~~

# Scalability

Index or page scoped policy reference records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for policy reference; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing policy reference, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked policy reference evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified policy reference state

# Testing

**Proposed; NotRun.** Profile update does not substitute missing rule
