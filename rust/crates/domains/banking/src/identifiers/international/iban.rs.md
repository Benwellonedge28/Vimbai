<!-- Iban; planned design only, no implementation claimed. -->

# Ownership

This file owns Iban evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Reference original approved scoped account identity only. Formatted identifier does not prove current ownership. Category: identifiers / international. Preserve the original iban observation identity independently of candidate or later status. Scope basis: original provider namespace, scoped account and aliases.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Iban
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

**Proposed; NotRun.** Two Books contain the same masked display account and provider name. Neither mapping can resolve through the other Book; account rename preserves prior linkage. Additional module case: Iban (identifiers / international): Use identical display aliases for separate Bank account IDs. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this iban observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Reference original approved scoped account identity only. Formatted identifier does not prove current ownership.
