<!-- Rights suspension; planned design only, no implementation claimed. -->

# Ownership

This file owns Rights suspension evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Track held interval and original rights independently; suspension is not deletion or settlement. Category: treasury shares. Preserve the original rights suspension observation identity independently of candidate or later status.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Rights suspension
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

**Proposed; NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count. Additional module case: Rights suspension (treasury shares): Retain authorized100 and issued60 as distinct; 40 remain unissued. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this rights suspension observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Track held interval and original rights independently; suspension is not deletion or settlement.
