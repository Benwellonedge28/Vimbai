<!-- Withdrawal; planned design only, no implementation claimed. -->

# Ownership

This file owns Withdrawal evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Record confirmed withdrawal flow only with exact currency, date and mandate; pending request excluded from realized series.

# Integration

~~~text
Qualified instrument and original custody/position evidence
   ↓
Withdrawal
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

**Proposed; NotRun.** Observed acquisition, settlement and costs (NotRun). Record externally confirmed execution for ten units at USD4 plus independently assessed USD2 fee. Custody confirms only six units delivered; preserve ten executed, six confirmed delivered and four unresolved. A cash confirmation cannot resolve the missing units. Retrying the same original trade does not duplicate execution. Accounting-recognized basis and posting require separate receipts; Investment sends neither trades nor money. Additional module case: IR71-06 (NotRun): Two otherwise equal input series have different contribution timing and fee treatment. Expected: Performance must retain declared method, exact flows and period; results do not substitute TWR for MWR or gross for net.
