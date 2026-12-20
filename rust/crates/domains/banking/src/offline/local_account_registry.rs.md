<!-- Local account registry; planned design only, no implementation claimed. -->

# Ownership

This file owns Local account registry evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Treat scope and identity as lookup keys while retaining original aliases; stable pagination may not cross owner boundaries. Category: offline. Preserve the original local account registry observation identity independently of candidate or later status.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Local account registry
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

**Proposed; NotRun.** Source import commits then reply is lost. Original request lookup returns one durable import and unchanged row count; a changed payload under the same ID conflicts. Additional module case: Local account registry (offline): Lose original processing reply; same key and basis resolve prior outcome while changed input conflicts. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this local account registry observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Treat scope and identity as lookup keys while retaining original aliases; stable pagination may not cross owner boundaries.
