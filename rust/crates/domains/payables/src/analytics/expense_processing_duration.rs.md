<!-- Expense processing duration; planned design only, no implementation claimed. -->

# Ownership

This file owns Expense processing duration evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Incomplete review durations remain censored; counts and covered records distinguish not finished from verified zero. Category: analytics. Preserve the original expense processing duration observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Expense processing duration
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

**Proposed; NotRun.** Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals. Additional module case: Expense processing duration (analytics): A first page within 501 qualified scoped records does not qualify full coverage. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this expense processing duration observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Incomplete review durations remain censored; counts and covered records distinguish not finished from verified zero.
