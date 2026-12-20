<!-- Entitlement adjustment; planned design only, no implementation claimed. -->

# Ownership

This file owns Entitlement adjustment evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Maintain original eligible holder, covered record-date units, independently observed exercises and unresolved residual. Category: corporate actions / conversions. Preserve the original entitlement adjustment observation identity independently of candidate or later status. Scope basis: issuer, class, governing edition and qualified action date.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Entitlement adjustment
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

**Proposed; NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count. Additional module case: Entitlement adjustment (corporate actions / conversions): Retain authorized100 and issued60 as distinct; 40 remain unissued. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this entitlement adjustment observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Maintain original eligible holder, covered record-date units, independently observed exercises and unresolved residual.
