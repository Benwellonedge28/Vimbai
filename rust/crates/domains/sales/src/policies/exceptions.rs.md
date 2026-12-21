<!-- Bind decision exceptions to action and revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind decision exceptions to action and revision.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Prior approved exception cannot apply to altered terms

# Integration

~~~text
Qualified exception and trigger context
   ↓
Bind decision exceptions to action and revision
   ↓
Sales guard
~~~

# Scalability

Index or page scoped exceptions records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for exceptions; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing exceptions, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked exceptions evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified exceptions state

# Testing

**Proposed; NotRun.** Quantity changed after approval rejects
