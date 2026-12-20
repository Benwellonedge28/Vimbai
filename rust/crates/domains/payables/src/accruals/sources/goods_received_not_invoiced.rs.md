<!-- Goods received not invoiced; planned design only, no implementation claimed. -->

# Ownership

This file owns Goods received not invoiced evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

From order10 at USD2 with seven accepted, USD14 goods receipt accrual candidate backed by accepted quantity; rejected or unconfirmed units cannot enter accrual evidence. Category: accruals / sources. Preserve the original goods received not invoiced observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Goods received not invoiced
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

**Proposed; NotRun.** Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone. Additional module case: Goods received not invoiced (accruals / sources): Ten units at USD2 and seven independently accepted qualify USD14; USD6 remains held. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this goods received not invoiced observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: From order10 at USD2 with seven accepted, USD14 goods receipt accrual candidate backed by accepted quantity; rejected or unconfirmed units cannot enter accrual evidence.
