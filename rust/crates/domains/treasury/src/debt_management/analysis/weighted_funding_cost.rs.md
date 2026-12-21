<!-- Advisory weighted funding cost; planned design only, no implementation claimed. -->

# Ownership

This file owns Rate result or incomplete.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

Do not weight undrawn limits or default missing rates; methodology explicit.

# Integration

~~~text
Covered drawn balances and comparable rates
   ↓
Advisory weighted funding cost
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
