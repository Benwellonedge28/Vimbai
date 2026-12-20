<!-- Bank statement binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Bank statement binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Pin exact qualified original bank statement occurrence and provider reconciliation scope without accepting by amount text alone. Category: banking / statements. Preserve the original bank statement binding observation identity independently of candidate or later status. Scope basis: independent source provider/bank observation and original settlement role.

# Integration

~~~text
Original scoped observation, qualified provider receipt and independent owner evidence
   ↓
Bank statement binding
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

**Proposed; NotRun.** Gross USD 100 and evidenced USD 3 fee imply USD 97 provider net; without qualified settlement receipt keep net projected, and without applied allocation no invoice amount changes. Additional module case: Bank statement binding (banking / statements): USD100 gross less USD3 observed fee yields computed USD97; until independently confirmed, net is projected and unapplied. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this bank statement binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Pin exact qualified original bank statement occurrence and provider reconciliation scope without accepting by amount text alone.
