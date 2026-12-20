<!-- Extraction request binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Extraction request binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Keep already recorded original document request and independently reviewed fields distinct; extracted amount cannot prove received quantity or liability. Category: extraction. Preserve the original extraction request binding observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Extraction request binding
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

**Proposed; NotRun.** Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone. Additional module case: Extraction request binding (extraction): Ten units at USD2 and seven independently accepted qualify USD14; USD6 remains held. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this extraction request binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Keep already recorded original document request and independently reviewed fields distinct; extracted amount cannot prove received quantity or liability.
