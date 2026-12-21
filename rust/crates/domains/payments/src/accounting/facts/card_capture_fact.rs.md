<!-- Card capture fact; planned design only, no implementation claimed. -->

# Ownership

This file owns Card capture fact evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Read existing imported card-capture role against matched exact original transaction identity and native amount. Confirmed capture is not confirmed settlement or committed posting.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Card capture fact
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

**Proposed; NotRun.** An approved evidence link references a ledger intent but reply has been lost. Verify the owner using original scoped operation before assigning posted; never resubmit as a new journal. Additional module case: Readable sample CARD-X USD80 plus separately observed till USD20 retains USD80 capture only, with both funds settlement and Ledger result unresolved.
