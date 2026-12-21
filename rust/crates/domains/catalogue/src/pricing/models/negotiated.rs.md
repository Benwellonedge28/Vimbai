<!-- Preserve qualified approved exact negotiated terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve qualified approved exact negotiated terms.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

New edition without deliberate approval cannot overwrite accepted price

# Integration

~~~text
Qualified agreement terms and proof
   ↓
Preserve qualified approved exact negotiated terms
   ↓
Sales quote readers
~~~

# Scalability

Index or page scoped negotiated records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for negotiated; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing negotiated, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked negotiated evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified negotiated state

# Testing

**Proposed; NotRun.** Current proposed12 doesn't change accepted10
