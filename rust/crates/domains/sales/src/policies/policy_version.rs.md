<!-- Pin governing Sales policy version; planned design only, no implementation claimed. -->

# Ownership

This file owns Pin governing Sales policy version.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Old approval invalid for new term revision

# Integration

~~~text
Qualified policy edition
   ↓
Pin governing Sales policy version
   ↓
Approval verification
~~~

# Scalability

Index or page scoped policy version records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for policy version; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing policy version, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked policy version evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified policy version state

# Testing

**Proposed; NotRun.** Approval for four fails after quantity rises to five
