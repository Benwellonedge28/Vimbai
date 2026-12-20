<!-- Settlement verification; planned design only, no implementation claimed. -->

# Ownership

This file owns Settlement verification evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Inject lost receipt and altered retry; permit one application by verified original operation only.

# Integration

~~~text
Original obligation, terms, Accounting or independently observed evidence
   ↓
Settlement verification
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

**Proposed; NotRun.** Migration and regression (NotRun). Maintain exact Treasury legacy API shapes, including historically lossy display conversions, without accepting binary float as authoritative money. Import equal row counts and exact total but swap two unrelated supplier IDs; refuse migration activation. Use receipt-level comparisons and maintain all original lineage. Benchmarks measure seeded scale and correctness without artificial business caps. Additional module case: Settlement verification: Equal counts and totals with swapped creditors fail exact relationship validation. Expected for this module: Inject lost receipt and altered retry; permit one application by verified original operation only.
