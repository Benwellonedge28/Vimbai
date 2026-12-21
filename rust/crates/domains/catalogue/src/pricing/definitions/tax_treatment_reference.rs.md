<!-- Reference applicable qualified classification without calculating tax; planned design only, no implementation claimed. -->

# Ownership

This file owns Reference applicable qualified classification without calculating tax.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Absent tax reference stays unresolved, not assumed zero

# Integration

~~~text
Qualified tax classification owner facts
   ↓
Reference applicable qualified classification without calculating tax
   ↓
Catalogue quote review
~~~

# Scalability

Index or page scoped tax treatment reference records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for tax treatment reference; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing tax treatment reference, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked tax treatment reference evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified tax treatment reference state

# Testing

**Proposed; NotRun.** Changing later reference doesn't alter historic accepted proof
