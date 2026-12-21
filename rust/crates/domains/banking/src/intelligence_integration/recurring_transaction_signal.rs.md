<!-- Recurring transaction signal; planned design only, no implementation claimed. -->

# Ownership

This file owns Recurring transaction signal evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Only read qualified independently observed advisory flag, true/unknown or false. A signal never triggers external action or unfounded determinations. Category: intelligence integration. Preserve the original recurring transaction signal observation identity independently of candidate or later status.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Recurring transaction signal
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

**Proposed; NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged. Additional module case: Recurring transaction signal (intelligence integration): Keep equal amounts while swapping their account relationships; qualify only correct identities. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this recurring transaction signal observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Only read qualified independently observed advisory flag, true/unknown or false. A signal never triggers external action or unfounded determinations.
