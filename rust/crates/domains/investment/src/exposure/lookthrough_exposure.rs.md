<!-- Lookthrough exposure; planned design only, no implementation claimed. -->

# Ownership

This file owns Lookthrough exposure evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Detect overlap and cycles in underlying ownership paths and avoid double counting instrument plus component view. Category: exposure. Preserve the original lookthrough exposure observation identity independently of candidate or later status. Scope basis: held position originals and exact scope at cut.

# Integration

~~~text
Qualified instrument and original custody/position evidence
   ↓
Lookthrough exposure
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

**Proposed; NotRun.** Risk, mandate and hypothetical proposals (NotRun). For a fully covered same-basis portfolio value USD100 with USD35 scoped issuer exposure, compare with an authorized 30% concentration limit and flag breach. A synthetic stress or rebalance outcome stays a proposal. Infeasible constraints produce Infeasible; no proposed or approved outcome can submit an order. Missing denominator leaves qualification unresolved. Additional module case: IR71-11 (NotRun): Two individually risky positions overlap by underlying exposure and their covariance source is missing. Expected: Preserve gross exposure, do not claim diversification benefit or double count same held interest. Keep the expected lookthrough exposure observation outcome scoped to that original subject.
