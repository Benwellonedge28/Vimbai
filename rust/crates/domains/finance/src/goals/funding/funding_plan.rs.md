<!-- Funding plan; planned design only, no implementation claimed. -->

# Ownership

This file owns Funding plan evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Distinguish available verified proceeds, conditional source, subscribed commitment and pending forecast; never infer eligible cash from headline amount. Category: goals / funding. Preserve the original funding plan observation identity independently of candidate or later status. Scope basis: goal ID, horizon and funded amount role.

# Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Funding plan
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

**Proposed; NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110. Additional module case: Funding plan (goals / funding): Put USD50 forecast beside USD100 verified and USD40 committed; verify USD60 current eligible and conditional evidence separate. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this funding plan observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Distinguish available verified proceeds, conditional source, subscribed commitment and pending forecast; never infer eligible cash from headline amount.
