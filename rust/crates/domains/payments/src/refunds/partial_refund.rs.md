<!-- Partial refund; planned design only, no implementation claimed. -->

# Ownership

This file owns Partial refund evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Use exact principal for requested portion and preserve remaining refundable capacity separately. Category: refunds. Preserve the original partial refund observation identity independently of candidate or later status. Scope basis: original receipt and independently observed refund status.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Partial refund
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

**Proposed; NotRun.** USD 25 refund requested on an observed USD 100 receipt. Do not mark refunded until independent provider confirms, then record original-linked evidence once; invoice/ledger effects remain owner-controlled. Additional module case: Partial refund (refunds): USD25 refund request on USD100 observation remains unqualified until separate provider evidence; retain same original scope and invoice or Ledger independence. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this partial refund observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Use exact principal for requested portion and preserve remaining refundable capacity separately.
