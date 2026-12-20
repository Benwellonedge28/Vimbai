<!-- Terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Terms evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Version exact unit, class, numeric terms, rights and effective schedule before activation. Category: instruments. Preserve the original terms observation identity independently of candidate or later status. Scope basis: original class, issuer and independently qualified status.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Terms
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

**Proposed; NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count. Additional module case: CE82-04 (NotRun): Supply previously approved floating reset but omit applicable new benchmark observation. Expected: Mark affected schedule incomplete; no guessed zero or stale rate substitution. CE82-14 (NotRun): Approve new terms after an earlier cash and ledger cut, then replay the prior authorized snapshot. Expected: Return old exact terms and evidence; new version applies only at authorized effective dates. Keep the expected terms observation outcome scoped to that original subject.
