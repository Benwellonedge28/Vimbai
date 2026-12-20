<!-- Stage a scoped correction; planned design only, no implementation claimed. -->

# Ownership

This file owns Collect correction intent against purchase history.

# Does not own

This file does not own Supplier credit issuance or refunds.

# Invariants

A linked correction request cannot rewrite accepted original

# Integration

~~~text
Purchases and original owner facts
   ↓
Stage a scoped correction
   ↓
Correction review
~~~

# Scalability

Use indexed lineage for partial corrections

# Determinism

Original and successor stay independently identifiable

# Resource safety

Check eligible remainder before request acceptance

# Errors

Excess or stale correction denied

# Serialization

Original reference, reason and expected revision

# Testing

**Proposed; NotRun.** One credited return does not erase nine original accepted units
