<!-- Cash burn; planned design only, no implementation claimed. -->

# Ownership

This file owns Cash burn evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Pin expense/cash basis and selected window; no unsupported future adequacy. Category: treasury management. Preserve the original cash burn observation identity independently of candidate or later status. Scope basis: authorized account and effective cut.

# Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Cash burn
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

**Proposed; NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity. Additional module case: Cash burn (treasury management): Remove one coverage source and report incomplete status rather than qualified zero. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this cash burn observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Pin expense/cash basis and selected window; no unsupported future adequacy.
