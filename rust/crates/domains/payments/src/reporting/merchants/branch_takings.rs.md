<!-- Branch takings; planned design only, no implementation claimed. -->

# Ownership

This file owns Branch takings evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Keep institution and stable branch identity with effective affiliation; a same-name branch cannot move source records across institution. Category: reporting / merchants. Preserve the original branch takings observation identity independently of candidate or later status. Scope basis: original source links, complete scope and authorized report view.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Branch takings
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

**Proposed; NotRun.** A report shows independently observed receipts and separately unconfirmed legacy settlement labels. Invalid scope returns no protected amounts or existence, and equal totals cannot override incorrect source links at cutover. Additional module case: Branch takings (reporting / merchants): Unconfirmed legacy labels stay unconfirmed; revoked scope reveals no protected amounts or existence and incorrect original associations block reconciliation. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this branch takings observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Keep institution and stable branch identity with effective affiliation; a same-name branch cannot move source records across institution.
