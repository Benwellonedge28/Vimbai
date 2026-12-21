<!-- Device capabilities; planned design only, no implementation claimed. -->

# Ownership

This file owns Device capabilities evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Advertised device feature metadata is not evidence of verified capture, stock movement or settlement; no device negotiation or activation. Category: pos / devices. Preserve the original device capabilities observation identity independently of candidate or later status. Scope basis: original till session, native tender and independent source confirmation.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Device capabilities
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

**Proposed; NotRun.** Register a synthetic receipt source and record acknowledgement. It is still neither authorized payment nor settled and cannot invoke any provider action. Additional module case: Device capabilities (pos / devices): Show registered synthetic source and acknowledgment without authorizing, settling, or invoking provider action. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this device capabilities observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Advertised device feature metadata is not evidence of verified capture, stock movement or settlement; no device negotiation or activation.
