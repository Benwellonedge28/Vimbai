<!-- Service review; planned design only, no implementation claimed. -->

# Ownership

This file owns Service review evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Capture existing reviewer disposition as versioned evidence; review neither authorizes new scope nor qualifies settlement. Category: service quality. Preserve the original service review observation identity independently of candidate or later status. Scope basis: qualified metric window and diagnosed evidence disposition.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Service review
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

**Proposed; NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged. Additional module case: Service review (service quality): Keep equal amounts while swapping their account relationships; qualify only correct identities. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this service review observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Capture existing reviewer disposition as versioned evidence; review neither authorizes new scope nor qualifies settlement.
