<!-- Replay identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Replay identity evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Distinguish same source ID and unchanged evidence from altered body or independent operation; return prior disposition on exact replay. Category: offline. Preserve the original replay identity observation identity independently of candidate or later status. Scope basis: locally observed context, original record identity and pending qualification.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Replay identity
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

**Proposed; NotRun.** Commit payment observation and lose response. Retrying original ID yields original receipt, then same ID/different payload returns conflict. No extra observed or financial movement is recorded. Additional module case: Replay identity (offline): Original durable observation receipt is returned on identical retry, while changed payload conflicts without extra effects. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this replay identity observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Distinguish same source ID and unchanged evidence from altered body or independent operation; return prior disposition on exact replay.
