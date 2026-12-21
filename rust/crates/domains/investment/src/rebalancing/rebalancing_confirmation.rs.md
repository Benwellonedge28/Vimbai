<!-- Rebalancing confirmation; planned design only, no implementation claimed. -->

# Ownership

This file owns Rebalancing confirmation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Require independently observed owner execution/accepted effects; no internal order submission.

# Integration

~~~text
Qualified instrument and original custody/position evidence
   ↓
Rebalancing confirmation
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

**Proposed; NotRun.** Risk, mandate and hypothetical proposals (NotRun). For a fully covered same-basis portfolio value USD100 with USD35 scoped issuer exposure, compare with an authorized 30% concentration limit and flag breach. A synthetic stress or rebalance outcome stays a proposal. Infeasible constraints produce Infeasible; no proposed or approved outcome can submit an order. Missing denominator leaves qualification unresolved. Additional module case: Rebalancing confirmation: Evaluate USD35 of USD100 against 30% only with covered denominator; no external action. Expected for this module: Require independently observed owner execution/accepted effects; no internal order submission.
