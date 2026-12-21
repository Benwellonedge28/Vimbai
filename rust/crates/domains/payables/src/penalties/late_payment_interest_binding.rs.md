<!-- Late payment interest binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Late payment interest binding evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Keep rate and applicable balance period with exact evidence; accrued, charged, settled and posted remain distinct. Category: penalties. Preserve the original late payment interest binding observation identity independently of candidate or later status.

# Integration

~~~text
Scoped creditor obligation, original invoice lineage and independent evidence
   ↓
Late payment interest binding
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

**Proposed; NotRun.** A USD 10 return request on an issued USD 100 bill does not reduce it. Authorized correction can produce USD 90 once through owner decisions, preserving original bill and evidence. Additional module case: Late payment interest binding (penalties): Expected USD10 return does not reduce owed balance absent approved corrected evidence. Perturbation check: retain the displayed amount but replace one of the qualified identity, role, or cutoff inputs for this late payment interest binding observation. The altered row remains distinct or becomes unresolved; its prior scoped source remains reproducible. Assert: Keep rate and applicable balance period with exact evidence; accrued, charged, settled and posted remain distinct.
