<!-- Consent validation; planned design only, no implementation claimed. -->

# Ownership

This file owns Consent validation evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Revalidate exact Book, account, operation and effective epoch against owner immediately before eligible durable effects.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Consent validation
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

**Proposed; NotRun.** A feed scope formerly authorized is revoked before a staged import resumes. Reject data retrieval and disclosure without revealing account details from the stale scope. Additional module case: BT77-08 (NotRun): Revoke feed consent after staging a page and before its commit. Expected: Do not activate the staged page under revoked authority; keep authorized audit history and clear transient secrets.
