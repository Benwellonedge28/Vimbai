<!-- Beneficiary reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Beneficiary reference evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Record role as separately verified scoped beneficiary relationship to historical observed record; cannot assign beneficiary or initiate anything.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Beneficiary reference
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

**Proposed; NotRun.** Two equal-value rows with different original scoped identities remain distinct; repeating same import cannot double count. Invalid precision must stay explicit rather than round into acceptance. Additional module case: Amount USD30 repeats for two beneficiary IDs; exact disputed relationship must not match the second because display name and amount coincide.
