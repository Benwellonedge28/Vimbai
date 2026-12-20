<!-- Custody account reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Custody account reference evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Use exact independently witnessed count and observed cut; an observation does not overwrite expected or recorded amount. Category: custody. Preserve the original custody account reference observation identity independently of candidate or later status. Scope basis: independent custodian identity and original position.

# Integration

~~~text
Qualified instrument and original custody/position evidence
   ↓
Custody account reference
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

**Proposed; NotRun.** Observed acquisition, settlement and costs (NotRun). Record externally confirmed execution for ten units at USD4 plus independently assessed USD2 fee. Custody confirms only six units delivered; preserve ten executed, six confirmed delivered and four unresolved. A cash confirmation cannot resolve the missing units. Retrying the same original trade does not duplicate execution. Accounting-recognized basis and posting require separate receipts; Investment sends neither trades nor money. Additional module case: Custody account reference (custody): Keep execution10, delivered6 and unresolved4 independent from the cash observation. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this custody account reference observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Use exact independently witnessed count and observed cut; an observation does not overwrite expected or recorded amount.
