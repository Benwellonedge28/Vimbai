<!-- Dividend; planned design only, no implementation claimed. -->

# Ownership

This file owns Dividend evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Distinguish eligible holder, declared amount, paid and posted. Category: instruments / rights. Preserve the original dividend observation identity independently of candidate or later status. Scope basis: original class, issuer and independently qualified status.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Dividend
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

**Proposed; NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count. Additional module case: CE82-11 (NotRun): On record date register 100 voting units but only 60 economic units in selected class basis. Expected: Compute separately using explicit denominators; never equate voting and economic percentages. CE82-15 (NotRun): Read a legacy debenture row marked paid with generated journal but no funding or ledger confirmation. Expected: Show legacy paid separately; do not certify observed or posted. Keep the expected dividend observation outcome scoped to that original subject.
