<!-- Active investment; planned design only, no implementation claimed. -->

# Ownership

This file owns Active investment evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Show existing activation only with qualified opening quantity, source and date; no posting inferred.

# Integration

~~~text
Qualified instrument and original custody/position evidence
   ↓
Active investment
   ↓
Authorized evidence, historical review, reconciliation and advisory consumers
~~~

# Scalability

Page by stable scoped original keys and a qualified cutoff; expose incomplete coverage independent of measure.

# Determinism

Keep original identities, evidence roles, owner revisions, exact quantities and effective/recorded scope distinct.

# Resource safety

Safe Rust only; use bounded work and retained evidence; honor cancellation without any inferred business effects.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, UnsupportedEdition or NotEvaluated.

# Serialization

Serialize versioned source references, scope and exact typed units; unknown, withheld, zero and unusable remain distinguishable.

# Testing

**Proposed; NotRun.** Scope and position identity (NotRun). Two instruments reuse ticker X in different markets; require matching issuer, issue and venue identity, not ticker. In a Book profile transition, retain exactly the approved stable positions without new permissions. Check Personal, Household, Community, Hustle, Sole Trader and Company. A separate legal owner has isolated position history and no automatic transfer. Additional module case: Active investment: Keep two ticker-X issues separate by original issuer, issue and venue. Expected for this module: Show existing activation only with qualified opening quantity, source and date; no posting inferred.
