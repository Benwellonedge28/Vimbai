<!-- Redemption; planned design only, no implementation claimed. -->

# Ownership

This file owns Redemption evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Bind redemption obligation and authorization under current terms; do not initiate funds. Category: instruments / rights. Preserve the original redemption observation identity independently of candidate or later status. Scope basis: original class, issuer and independently qualified status.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Redemption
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

**Proposed; NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count. Additional module case: CE82-06 (NotRun): Approve debt-for-equity proposal with one component receipt missing. Expected: Status remains partial or unknown; no full closure or increased outstanding ownership. CE82-13 (NotRun): Add legal evidence that certain debt is forgiven while related payment or accounting outcome remains unobserved. Expected: Keep discharge, cash (none observed) and posted derecognition independently qualified. Keep the expected redemption observation outcome scoped to that original subject.
