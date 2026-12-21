<!-- Document translated view basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Native and translated columns with provenance.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

No currency execution inferred from USD220 illustration.

# Integration

~~~text
Native balances and approved rate references
   ↓
Document translated view basis
   ↓
Authorized advisory and evidence review consumers
~~~

# Scalability

Bound scope and time windows; page original facts with fixed cursor coverage.

# Determinism

Pin source revision, native denomination and the effective cut.

# Resource safety

Do not elevate partial or stale observations into qualified actions.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact source refs, separate proof state and version.

# Testing

**Proposed; NotRun.** USD 100 plus EUR 100 remain separate unless the intended view has a qualified rate of 1.20 USD/EUR; then USD 220 is a view only, not a conversion or hedge.
