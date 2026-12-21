<!-- Apply matched accrual capacity once; planned design only, no implementation claimed. -->

# Ownership

This file owns Link and exact residual.

# Does not own

This file does not own Authorizing posting.

# Invariants

Conserve consumed estimate and bill linkage with CAS; reapproval required on divergence.

# Integration

~~~text
Scoped approved correlation
   ↓
Apply matched accrual capacity once
   ↓
Accrual review
~~~

# Scalability

Index original IDs.

# Determinism

Pin effective estimate and revision.

# Resource safety

No duplicated coverage.

# Errors

ApplicationConflict.

# Serialization

Accrual, invoice and applied amount.

# Testing

**Proposed; NotRun.** Matched USD100 invoice never adds second USD100 exposure.
