<!-- Currency exposure binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Currency exposure binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Preserve original denomination and validated directional conversion separately; rendered view cannot change source amount. Category: trade finance / evaluation. Preserve the original currency exposure binding observation identity independently of candidate or later status. Scope basis: document, obligation and issuer scope.

# Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Currency exposure binding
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

**Proposed; NotRun.** A trade-finance record carries a legacy paid label but no matched bank receipt. Show settlement unverified and leave owner balance unchanged. Additional module case: Currency exposure binding (trade finance / evaluation): Replace bank proof with a legacy paid label; keep outcome unverified. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this currency exposure binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Preserve original denomination and validated directional conversion separately; rendered view cannot change source amount.
