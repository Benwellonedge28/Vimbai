<!-- Bind time-based rate and accepted measurement period; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind time-based rate and accepted measurement period.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Observed or approved duration must not be assumed from deadline

# Integration

~~~text
Qualified rate and duration basis
   ↓
Bind time-based rate and accepted measurement period
   ↓
Commercial compare
~~~

# Scalability

Index or page scoped time based records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for time based; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing time based, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked time based evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified time based state

# Testing

**Proposed; NotRun.** R2 rate increase doesn't alter old timed quote
