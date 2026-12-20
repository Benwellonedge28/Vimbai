<!-- Verify genuine funding evidence independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate authorization and observed amount.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

Unused capacity cannot become cash or borrowing authority.

# Integration

~~~text
Approved limit and verified draw receipt
   ↓
Verify genuine funding evidence independently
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

**Proposed; NotRun.** **NotRun.** An approved USD 1,000 credit limit has verified draws of USD 200. Display limit and draws separately; unused notional capacity is not verified cash or a new borrowing authorization.
