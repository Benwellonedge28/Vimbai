<!-- Closing balance; planned design only, no implementation claimed. -->

# Ownership

This file owns Closing balance evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Closing role ties to covered imported rows and cutoff; endpoint alone cannot certify statement completeness. Category: balances / categories. Preserve the original closing balance observation identity independently of candidate or later status. Scope basis: scoped account, denomination and balance role.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Closing balance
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

**Proposed; NotRun.** An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis. Additional module case: Closing balance (balances / categories): Keep missing, exact zero and booked USD100 distinct from USD20 verified available. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this closing balance observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Closing role ties to covered imported rows and cutoff; endpoint alone cannot certify statement completeness.
