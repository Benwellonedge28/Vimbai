<!-- Verify historical fiscal identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Valid source vector or mismatch.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

Equal balances across years cannot replace correct covered identity.

# Integration

~~~text
Entity, fiscal edition and independently observed cut
   ↓
Verify historical fiscal identity
   ↓
Authorized scoped review projection
~~~

# Scalability

Page only the covered source population.

# Determinism

Pin original source revisions, effective cut and native units.

# Resource safety

No mutation from an incomplete observation or advisory projection.

# Errors

ScopeMismatch, EvidenceIncomplete.

# Serialization

Carry stable underlying references, effective cut and typed outcome.

# Testing

**Proposed; NotRun.** **NotRun.** Fiscal-year F2 input must not overwrite the F1 original for the same sovereign entity. Two USD 100 balances linked to the wrong periods cannot reconcile.
