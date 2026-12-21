<!-- Debt sustainability inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns Debt sustainability inputs evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Independently qualified debt position versus projected sources stay separate; headroom never equals cash received. Category: sovereign treasury / public debt. Preserve the original debt sustainability inputs observation identity independently of candidate or later status. Scope basis: fund, purpose and fiscal year.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Debt sustainability inputs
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

**Proposed; NotRun.** An approved USD 1,000 credit limit has verified draws of USD 200. Display limit and draws separately; unused notional capacity is not verified cash or a new borrowing authorization. Additional module case: Debt sustainability inputs (sovereign treasury / public debt): With USD1,000 capacity and USD200 verified proceeds, undrawn capacity is not current cash. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this debt sustainability inputs observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Independently qualified debt position versus projected sources stay separate; headroom never equals cash received.
