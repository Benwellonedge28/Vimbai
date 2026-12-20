<!-- Business day binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Business day binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Retain institution and original business-day convention at creation; a later calendar version doesn't silently move recorded cash events. Category: time. Preserve the original business day binding observation identity independently of candidate or later status.

# Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Business day binding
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

**Proposed; NotRun.** Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate. Additional module case: Business day binding (time): Advance current revision after capturing original evidence, then resolve original identity without reapplying. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this business day binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Retain institution and original business-day convention at creation; a later calendar version doesn't silently move recorded cash events.
