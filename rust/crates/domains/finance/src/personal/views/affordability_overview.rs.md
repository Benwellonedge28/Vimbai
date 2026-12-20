<!-- Affordability overview; planned design only, no implementation claimed. -->

# Ownership

This file owns Affordability overview evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Use verified eligible amounts and separately modeled assumptions on comparable dates; conditional resources cannot qualify current affordability. Category: personal / views. Preserve the original affordability overview observation identity independently of candidate or later status. Scope basis: owner and accounting jurisdiction scope.

# Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Affordability overview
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

**Proposed; NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110. Additional module case: Affordability overview (personal / views): Put USD50 forecast beside USD100 verified and USD40 committed; verify USD60 current eligible and conditional evidence separate. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this affordability overview observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Use verified eligible amounts and separately modeled assumptions on comparable dates; conditional resources cannot qualify current affordability.
