<!-- Attach exact qualified milestone basis to quote terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Attach exact qualified milestone basis to quote terms.

# Does not own

This file does not own Policy approval, customer contact, pricing authority outside the named record, inventory movement, settlement or Ledger execution.

# Invariants

Milestone schedule doesn't prove acceptance or payment

# Integration

~~~text
Approved milestone reference and amount
   ↓
Attach exact qualified milestone basis to quote terms
   ↓
Offer review
~~~

# Scalability

Index or page scoped milestone records at a named owner snapshot

# Determinism

Pin identifiers, units and source revisions for milestone; equivalent replay must give the same effect

# Resource safety

Check live scope before accessing milestone, bound data by configured resources, and require Safe Rust

# Errors

Unknown, mismatched or revoked milestone evidence does not authorize a substitute action

# Serialization

Canonical Book and source keys, evidence cut, exact typed values and qualified milestone state

# Testing

**Proposed; NotRun.** New per-milestone price leaves historical approved quote intact
