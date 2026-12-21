<!-- Settlement instruction reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Settlement instruction reference evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Keep an original obligation, independent observation and applied/posting outcome separate; transport success is not settlement. Category: treasury operations. Preserve the original settlement instruction reference observation identity independently of candidate or later status.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Settlement instruction reference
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

**Proposed; NotRun.** A recorded internal movement updates a fixture's scoped accounts but its receipt response is lost. Reconcile original operation once; no bank transfer occurred and no second cash record is created. Additional module case: Settlement instruction reference (treasury operations): Re-resolve the original observed outcome without executing another effect. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this settlement instruction reference observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Keep an original obligation, independent observation and applied/posting outcome separate; transport success is not settlement.
