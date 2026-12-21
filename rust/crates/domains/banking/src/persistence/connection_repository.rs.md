<!-- Connection repository; planned design only, no implementation claimed. -->

# Ownership

This file owns Connection repository evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Authorized reader can reconstruct abstract original relation membership after historical migrations; no credentials, connection I/O, or access changes.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Connection repository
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

**Proposed; NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged. Additional module case: Equal counts at two repository generations with one reassigned Book ID require unresolved historical evidence instead of claiming original matches.
