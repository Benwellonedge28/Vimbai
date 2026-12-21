<!-- Selection; planned design only, no implementation claimed. -->

# Ownership

This file owns Selection evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Record the observed selection reason and source version; do not automatically turn the selected proposal into an authorized instruction. Category: financing / lifecycle. Preserve the original selection observation identity independently of candidate or later status. Scope basis: facility or proposal identity, term and assumption vintage.

# Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Selection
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

**Proposed; NotRun.** A trade-finance record carries a legacy paid label but no matched bank receipt. Show settlement unverified and leave owner balance unchanged. Additional module case: Selection (financing / lifecycle): Replace bank proof with a legacy paid label; keep outcome unverified. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this selection observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Record the observed selection reason and source version; do not automatically turn the selected proposal into an authorized instruction.
