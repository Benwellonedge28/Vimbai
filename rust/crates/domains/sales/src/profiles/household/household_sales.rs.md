<!-- Bind household record defaults; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind household record defaults.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Household membership doesn't confer financial authority

# Integration

~~~text
Book audience and profile edition
   ↓
Bind household record defaults
   ↓
Sales view
~~~

# Scalability

Index or page scoped household sales records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for household sales; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing household sales, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked household sales evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified household sales state

# Testing

**Proposed; NotRun.** Role without order authority may view if separately allowed
