<!-- Investment exposure; planned design only, no implementation claimed. -->

# Ownership

This file owns Investment exposure evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Report risk amount by source, original currency and coverage, separate from settled obligation. Category: integration / investment. Preserve the original investment exposure observation identity independently of candidate or later status. Scope basis: independent originating domain and version.

# Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Investment exposure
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

**Proposed; NotRun.** Two Books share an account nickname; importing a plan with the wrong original ID fails rather than remapping by name. Additional module case: Investment exposure (integration / investment): Reuse a reference in a separate Book and verify disclosure stays within the original authorized scope. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this investment exposure observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Report risk amount by source, original currency and coverage, separate from settled obligation.
