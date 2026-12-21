<!-- Conflict resolution rules; planned design only, no implementation claimed. -->

# Ownership

This file owns Conflict resolution rules evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Resolve against current authority by original intent; no last-write-wins for positions.

# Integration

~~~text
Qualified instrument and original custody/position evidence
   ↓
Conflict resolution rules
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

**Proposed; NotRun.** Offline recovery and official financial effects (NotRun). Capture external transaction receipt while offline with policy revision 4. Current owner rejects application in revision 5; retain unconfirmed observation but no authoritative mutation. If a separate operation did commit before response loss, resolve original ID exactly once. A corresponding Accounting proposal is not posting; require matched durable Ledger Services receipt. Replay while preserving the historic cutoff. Additional module case: Conflict resolution rules: New owner policy can invalidate offline provisional evidence; no duplicate after a lost outcome. Expected for this module: Resolve against current authority by original intent; no last-write-wins for positions.
