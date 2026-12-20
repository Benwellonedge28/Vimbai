<!-- Acquirer binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Acquirer binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Preserve original opaque acquirer reference and independently observed settlement receipt separate from posted Accounting or applied invoice; no card, network or provider interaction. Category: cards / settlement. Preserve the original acquirer binding observation identity independently of candidate or later status. Scope basis: original authorized captured observation and independently settled status.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Acquirer binding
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

**Proposed; NotRun.** Gross USD 100 and evidenced USD 3 fee imply USD 97 provider net; without qualified settlement receipt keep net projected, and without applied allocation no invoice amount changes. Additional module case: Acquirer binding (cards / settlement): USD100 gross less USD3 observed fee yields computed USD97; until independently confirmed, net is projected and unapplied. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this acquirer binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Preserve original opaque acquirer reference and independently observed settlement receipt separate from posted Accounting or applied invoice; no card, network or provider interaction.
