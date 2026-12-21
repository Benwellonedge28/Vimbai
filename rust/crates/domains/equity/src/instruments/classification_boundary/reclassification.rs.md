<!-- Reclassification; planned design only, no implementation claimed. -->

# Ownership

This file owns Reclassification evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Link new authoritative classification and evidence cut, retaining prior component and posted history. Category: instruments / classification boundary. Preserve the original reclassification observation identity independently of candidate or later status. Scope basis: original class, issuer and independently qualified status.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Reclassification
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

**Proposed; NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count. Additional module case: CE82-06 (NotRun): Approve debt-for-equity proposal with one component receipt missing. Expected: Status remains partial or unknown; no full closure or increased outstanding ownership. CE82-14 (NotRun): Approve new terms after an earlier cash and ledger cut, then replay the prior authorized snapshot. Expected: Return old exact terms and evidence; new version applies only at authorized effective dates. Keep the expected reclassification observation outcome scoped to that original subject.
