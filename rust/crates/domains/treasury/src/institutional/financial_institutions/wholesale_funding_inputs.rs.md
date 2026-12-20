<!-- Wholesale funding inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns Wholesale funding inputs evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Distinguish available verified proceeds, conditional source, subscribed commitment and pending forecast; never infer eligible cash from headline amount. Category: institutional / financial institutions. Preserve the original wholesale funding inputs observation identity independently of candidate or later status. Scope basis: program or mandate ID and cash-flow clock.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Wholesale funding inputs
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

**Proposed; NotRun.** An approved reference for Book A cannot be reused for Book B even with equal display institution. A lender reference is not an approval or funding receipt. Additional module case: Wholesale funding inputs (institutional / financial institutions): Use matching labels under different Book owners and ensure no cross-scope linkage. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this wholesale funding inputs observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Distinguish available verified proceeds, conditional source, subscribed commitment and pending forecast; never infer eligible cash from headline amount.
