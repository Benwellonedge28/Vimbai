<!-- Stage new variant operation with exact source evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Stage new variant operation with exact source evidence.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Lost reply should resolve original operation without duplicate

# Integration

~~~text
Qualified import plan and source keys
   ↓
Stage new variant operation with exact source evidence
   ↓
Catalogue intake
~~~

# Scalability

Index or page scoped creation records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for creation; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing creation, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked creation evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified creation state

# Testing

**Proposed; NotRun.** Replaced vendor link with same count rejects
