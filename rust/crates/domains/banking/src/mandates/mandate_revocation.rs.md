<!-- Mandate revocation; planned design only, no implementation claimed. -->

# Ownership

This file owns Mandate revocation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Display prior independently observed revocation without changing permissions. Preserve historical and present availability separately. Category: ownership. Preserve the original mandate revocation observation identity independently of candidate or later status.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Mandate revocation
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

**Proposed; NotRun.** A feed scope formerly authorized is revoked before a staged import resumes. Reject data retrieval and disclosure without revealing account details from the stale scope. Additional module case: Mandate revocation (ownership): Revoke visibility between reads; no titles, totals or other metadata disclosed. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this mandate revocation observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Display prior independently observed revocation without changing permissions. Preserve historical and present availability separately.
