<!-- Recurring collection; planned design only, no implementation claimed. -->

# Ownership

This file owns Recurring collection evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Compare historical reported standing collection and independent actual receipt only; recorded schedule does not dispatch or settle a collection.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Recurring collection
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

**Proposed; NotRun.** Gross USD 100 and evidenced USD 3 fee imply USD 97 provider net; without qualified settlement receipt keep net projected, and without applied allocation no invoice amount changes. Additional module case: Synthetic series A/5 expected USD12 and row A/4 observed USD12: keep A/5 unverified rather than applying previous occurrence receipt.
