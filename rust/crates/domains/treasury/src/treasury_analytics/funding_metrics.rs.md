<!-- Funding metrics; planned design only, no implementation claimed. -->

# Ownership

This file owns Funding metrics evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Distinguish available verified proceeds, conditional source, subscribed commitment and pending forecast; never infer eligible cash from headline amount. Category: treasury analytics. Preserve the original funding metrics observation identity independently of candidate or later status. Scope basis: declared metric basis and full sample coverage.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Funding metrics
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

**Proposed; NotRun.** A USD 20 expected inflow does not increase qualified current cash. A model may forecast the additional USD 20 while maintaining observation and confidence evidence separately. Additional module case: Funding metrics (treasury analytics): Projected USD20 must not become current available funds. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this funding metrics observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Distinguish available verified proceeds, conditional source, subscribed commitment and pending forecast; never infer eligible cash from headline amount.
