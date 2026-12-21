<!-- Outstanding carry forward; planned design only, no implementation claimed. -->

# Ownership

This file owns Outstanding carry forward evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Separate qualified pending principal, unresolved match and historical requested values without collapsing to zero. Category: outstanding / lifecycle. Preserve the original outstanding carry forward observation identity independently of candidate or later status. Scope basis: unresolved original row and applicable control roles.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Outstanding carry forward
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

**Proposed; NotRun.** Two USD 30 statement rows share a reference; without independent distinguishing evidence no automatic choice is made. An existing accepted match prevents replay from assigning the same entry again. Additional module case: Outstanding carry forward (outstanding / lifecycle): Keep two equally strong USD30 candidates unresolved. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this outstanding carry forward observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Separate qualified pending principal, unresolved match and historical requested values without collapsing to zero.
