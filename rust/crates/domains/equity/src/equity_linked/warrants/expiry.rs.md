<!-- Expiry; planned design only, no implementation claimed. -->

# Ownership

This file owns Expiry evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Apply only verified effective expiry to outstanding options, preserving historical dilution estimates. Category: equity linked / warrants. Preserve the original expiry observation identity independently of candidate or later status. Scope basis: instrument identity, terms version and evidence for effects.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Expiry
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

**Proposed; NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count. Additional module case: CE82-08 (NotRun): Offer one warrant but no valid exercised allocation. Expected: Report potential dilution separately; issued and outstanding units stay unchanged. CE82-14 (NotRun): Approve new terms after an earlier cash and ledger cut, then replay the prior authorized snapshot. Expected: Return old exact terms and evidence; new version applies only at authorized effective dates. Keep the expected expiry observation outcome scoped to that original subject.
