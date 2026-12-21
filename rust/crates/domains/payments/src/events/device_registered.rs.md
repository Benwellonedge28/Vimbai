<!-- Device registered; planned design only, no implementation claimed. -->

# Ownership

This file owns Device registered evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Existing scoped registered-device observation is not authentication, grant or payment source qualification. Does not register devices. Category: events. Preserve the original device registered observation identity independently of candidate or later status. Scope basis: original observed event lineage and independent durable proof.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Device registered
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

**Proposed; NotRun.** Register a synthetic receipt source and record acknowledgement. It is still neither authorized payment nor settled and cannot invoke any provider action. Additional module case: Device registered (events): Show registered synthetic source and acknowledgment without authorizing, settling, or invoking provider action. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this device registered observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Existing scoped registered-device observation is not authentication, grant or payment source qualification. Does not register devices.
