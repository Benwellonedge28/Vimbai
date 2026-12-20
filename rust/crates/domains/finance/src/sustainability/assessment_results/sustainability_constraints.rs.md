<!-- Present available headroom separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Constraint snapshot with forecast distinct.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

100 verified minus 40 committed is 60, never plus forecasts.

# Integration

~~~text
Qualified known commitments and baseline liquidity
   ↓
Present available headroom separately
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

**Proposed; NotRun.** **NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110.
