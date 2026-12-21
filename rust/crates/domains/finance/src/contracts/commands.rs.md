<!-- Commands; planned design only, no implementation claimed. -->

# Ownership

This file owns Commands evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Display existing command request metadata and original owner outcome separately; command documents cannot dispatch anything during read. Category: contracts. Preserve the original commands observation identity independently of candidate or later status.

# Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Commands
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

**Proposed; NotRun.** Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate. Additional module case: Commands (contracts): Advance current revision after capturing original evidence, then resolve original identity without reapplying. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this commands observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Display existing command request metadata and original owner outcome separately; command documents cannot dispatch anything during read.
