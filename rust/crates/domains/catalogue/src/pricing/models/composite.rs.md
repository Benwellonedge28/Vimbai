<!-- Bind composite cost terms to exact component IDs; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind composite cost terms to exact component IDs.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Equal total not proof of identical components; graph cycles refused

# Integration

~~~text
Qualified component references and scoped ModelRef
   ↓
Bind composite cost terms to exact component IDs
   ↓
Bundle quote proposal
~~~

# Scalability

Index or page scoped composite records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for composite; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing composite, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked composite evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified composite state

# Testing

**Proposed; NotRun.** A-B-A cannot activate when all prices agree
