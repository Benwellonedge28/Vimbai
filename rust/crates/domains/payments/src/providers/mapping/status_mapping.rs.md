<!-- Status mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns Status mapping evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Keep provider label and qualified observed interpretation independently visible; unknown labels do not mean accepted, paid or rejected. Category: providers / mapping. Preserve the original status mapping observation identity independently of candidate or later status.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Status mapping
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

**Proposed; NotRun.** Register a synthetic receipt source and record acknowledgement. It is still neither authorized payment nor settled and cannot invoke any provider action. Additional module case: Status mapping (providers / mapping): Show registered synthetic source and acknowledgment without authorizing, settling, or invoking provider action. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this status mapping observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Keep provider label and qualified observed interpretation independently visible; unknown labels do not mean accepted, paid or rejected.
