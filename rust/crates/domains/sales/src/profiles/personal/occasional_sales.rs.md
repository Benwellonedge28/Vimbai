<!-- Set benign personal sale defaults safely; planned design only, no implementation claimed. -->

# Ownership

This file owns Set benign personal sale defaults safely.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Defaults don't weaken exact revision checks

# Integration

~~~text
Personal profile and action prerequisites
   ↓
Set benign personal sale defaults safely
   ↓
Draft form
~~~

# Scalability

Index or page scoped occasional sales records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for occasional sales; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing occasional sales, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked occasional sales evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified occasional sales state

# Testing

**Proposed; NotRun.** Personal draft keeps canonical identity and independent proof gate
