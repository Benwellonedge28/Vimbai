<!-- Foreign exchange adjustment; planned design only, no implementation claimed. -->

# Ownership

This file owns Foreign exchange adjustment evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Record authorized historical observations with ordered pair, source basis and independent execution evidence; no trade or rate fallback. Category: adjustments / categories. Preserve the original foreign exchange adjustment observation identity independently of candidate or later status. Scope basis: source observation and correction relationship.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Foreign exchange adjustment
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

**Proposed; NotRun.** A USD 5 bank fee is verified; candidate expense has no posted status until qualified receipt. Lose response after posting; lookup by original ID reconciles one receipt rather than a second posting. Additional module case: Foreign exchange adjustment (adjustments / categories): Observe USD5 fee and then withhold independent accounting receipt; no posted claim. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this foreign exchange adjustment observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Record authorized historical observations with ordered pair, source basis and independent execution evidence; no trade or rate fallback.
