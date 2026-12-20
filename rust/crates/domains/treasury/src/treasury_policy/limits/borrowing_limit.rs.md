<!-- Borrowing limit; planned design only, no implementation claimed. -->

# Ownership

This file owns Borrowing limit evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Show existing scoped historical ceiling and separate verified drawn amount; unused limit not current cash. Category: treasury policy / limits. Preserve the original borrowing limit observation identity independently of candidate or later status. Scope basis: source policy edition and operational scope.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Borrowing limit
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

**Proposed; NotRun.** An approved USD 1,000 credit limit has verified draws of USD 200. Display limit and draws separately; unused notional capacity is not verified cash or a new borrowing authorization. Additional module case: Borrowing limit (treasury policy / limits): With USD1,000 capacity and USD200 verified proceeds, undrawn capacity is not current cash. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this borrowing limit observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Show existing scoped historical ceiling and separate verified drawn amount; unused limit not current cash.
