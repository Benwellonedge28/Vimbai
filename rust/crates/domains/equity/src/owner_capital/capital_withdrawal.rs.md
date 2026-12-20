<!-- Capital withdrawal; planned design only, no implementation claimed. -->

# Ownership

This file owns Capital withdrawal evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Read already observed withdrawal or approved candidate status, no cash movement. Do not reduce balance without observed applied evidence. Category: owner capital. Preserve the original capital withdrawal observation identity independently of candidate or later status. Scope basis: original owner capital, contribution basis and separate proof of receipt.

# Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Capital withdrawal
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

**Proposed; NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count. Additional module case: Capital withdrawal (owner capital): Retain authorized100 and issued60 as distinct; 40 remain unissued. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this capital withdrawal observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Read already observed withdrawal or approved candidate status, no cash movement. Do not reduce balance without observed applied evidence.
