<!-- Native debt mix; planned design only, no implementation claimed. -->

# Ownership

This file owns Distinct currency buckets.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

Do not convert unless explicitly qualified view; never imply conversion transaction.

# Integration

~~~text
Qualified draw balance by currency
   ↓
Native debt mix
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

**Proposed; NotRun.** **NotRun.** USD 100 plus EUR 100 remain separate unless the intended view has a qualified rate of 1.20 USD/EUR; then USD 220 is a view only, not a conversion or hedge.
