<!-- Duplicate payment signal; planned design only, no implementation claimed. -->

# Ownership

This file owns Duplicate payment signal evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Provide recordkeeping warning from exact scoped original source identity only; never automatically reverse or classify fraud.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Duplicate payment signal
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

**Proposed; NotRun.** Two equal-value rows with different original scoped identities remain distinct; repeating same import cannot double count. Invalid precision must stay explicit rather than round into acceptance. Additional module case: Two scoped USD20 receipts with different original IDs remain distinct, while an exact same receipt replay has one counted occurrence.
