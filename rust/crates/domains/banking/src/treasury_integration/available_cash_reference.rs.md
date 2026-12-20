<!-- Available cash reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Available cash reference evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Only independent evidence for exact required role and cut qualifies availability; verified ledger balance cannot substitute for available cash. Category: treasury integration. Preserve the original available cash reference observation identity independently of candidate or later status.

# Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Available cash reference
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

**Proposed; NotRun.** An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis. Additional module case: Available cash reference (treasury integration): Keep missing, exact zero and booked USD100 distinct from USD20 verified available. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this available cash reference observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Only independent evidence for exact required role and cut qualifies availability; verified ledger balance cannot substitute for available cash.
