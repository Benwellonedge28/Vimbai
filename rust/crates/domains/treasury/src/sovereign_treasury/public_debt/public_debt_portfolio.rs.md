<!-- Public debt portfolio; planned design only, no implementation claimed. -->

# Ownership

This file owns Public debt portfolio evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Retain exact currency, issue and authority-level obligations; fiscal consolidation displays only, does not alter obligations. Category: sovereign treasury / public debt. Preserve the original public debt portfolio observation identity independently of candidate or later status. Scope basis: fund, purpose and fiscal year.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Public debt portfolio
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

**Proposed; NotRun.** Fiscal-year F2 input must not overwrite the F1 original for the same sovereign entity. Two USD 100 balances linked to the wrong periods cannot reconcile. Additional module case: Public debt portfolio (sovereign treasury / public debt): Advance fiscal edition and preserve the requested historical cut. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this public debt portfolio observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Retain exact currency, issue and authority-level obligations; fiscal consolidation displays only, does not alter obligations.
