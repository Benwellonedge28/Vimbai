<!-- Returned payment; planned design only, no implementation claimed. -->

# Ownership

This file owns Returned payment evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Display original payment and recorded return separately; exact source confirmation and independently qualified posting determine recorded status only. Category: reversals. Preserve the original returned payment observation identity independently of candidate or later status. Scope basis: original confirmed observation and independently proven scoped reversal.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Returned payment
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

**Proposed; NotRun.** USD 25 refund requested on an observed USD 100 receipt. Do not mark refunded until independent provider confirms, then record original-linked evidence once; invoice/ledger effects remain owner-controlled. Additional module case: Returned payment (reversals): USD25 refund request on USD100 observation remains unqualified until separate provider evidence; retain same original scope and invoice or Ledger independence. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this returned payment observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Display original payment and recorded return separately; exact source confirmation and independently qualified posting determine recorded status only.
