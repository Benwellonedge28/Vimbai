<!-- Retain historical availability and scope after retirement; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain historical availability and scope after retirement.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Retirement does not delete quoted edition identity

# Integration

~~~text
Qualified retired status and exact historical ref
   ↓
Retain historical availability and scope after retirement
   ↓
Quote history
~~~

# Scalability

Index or page scoped retirement records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for retirement; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing retirement, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked retirement evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified retirement state

# Testing

**Proposed; NotRun.** Earlier quote resolves retired variant by original ID
