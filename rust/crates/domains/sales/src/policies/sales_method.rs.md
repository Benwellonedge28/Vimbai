<!-- Record chosen sales method and prerequisites; planned design only, no implementation claimed. -->

# Ownership

This file owns Record chosen sales method and prerequisites.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Method classification cannot grant access

# Integration

~~~text
Configured scope and approved method
   ↓
Record chosen sales method and prerequisites
   ↓
Sales drafting
~~~

# Scalability

Index or page scoped sales method records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for sales method; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing sales method, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked sales method evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified sales method state

# Testing

**Proposed; NotRun.** Hustle can draft offline without company registration, not post
