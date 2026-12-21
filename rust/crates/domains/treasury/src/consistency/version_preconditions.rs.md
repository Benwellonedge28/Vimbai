<!-- Version preconditions; planned design only, no implementation claimed. -->

# Ownership

This file owns Version preconditions evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Record immutable original edition and successor as separate facts; unknown versions cannot collapse to latest. Category: consistency. Preserve the original version preconditions observation identity independently of candidate or later status. Scope basis: original operation and expected revision.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Version preconditions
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

**Proposed; NotRun.** A recorded internal movement updates a fixture's scoped accounts but its receipt response is lost. Reconcile original operation once; no bank transfer occurred and no second cash record is created. Additional module case: Version preconditions (consistency): Re-resolve the original observed outcome without executing another effect. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this version preconditions observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Record immutable original edition and successor as separate facts; unknown versions cannot collapse to latest.
