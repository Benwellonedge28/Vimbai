<!-- Institution acquisition; planned design only, no implementation claimed. -->

# Ownership

This file owns Institution acquisition evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Bind already observed scoped asset or interest acquisition facts to original owner and date; candidate valuation does not imply completed purchase. Category: institutions / lifecycle. Preserve the original institution acquisition observation identity independently of candidate or later status. Scope basis: provider, institution and recognized branch identity.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Institution acquisition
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

**Proposed; NotRun.** Two Books contain the same masked display account and provider name. Neither mapping can resolve through the other Book; account rename preserves prior linkage. Additional module case: Institution acquisition (institutions / lifecycle): Use identical display aliases for separate Bank account IDs. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this institution acquisition observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Bind already observed scoped asset or interest acquisition facts to original owner and date; candidate valuation does not imply completed purchase.
