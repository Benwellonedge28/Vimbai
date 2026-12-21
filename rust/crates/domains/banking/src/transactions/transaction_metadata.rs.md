<!-- Transaction metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns Transaction metadata evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Original data fields and abstract scoped identifiers only; unsupported metadata must not become authority, instructions or financial effects. Category: transactions. Preserve the original transaction metadata observation identity independently of candidate or later status. Scope basis: qualified original transaction and recorded booking/value-date roles.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Transaction metadata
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

**Proposed; NotRun.** Two Books contain the same masked display account and provider name. Neither mapping can resolve through the other Book; account rename preserves prior linkage. Additional module case: Transaction metadata (transactions): Use identical display aliases for separate Bank account IDs. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this transaction metadata observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Original data fields and abstract scoped identifiers only; unsupported metadata must not become authority, instructions or financial effects.
