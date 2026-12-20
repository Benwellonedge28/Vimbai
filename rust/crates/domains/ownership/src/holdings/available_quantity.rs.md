<!-- Available quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns Available quantity evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Compute eligible units net of effective disjoint restrictions and own pending commits, never count locked units as available.

# Integration

~~~text
Ownership evidence from original holder/object relationship authority
   ↓
Available quantity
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

**Proposed; NotRun.** Independent custody and succession evidence (NotRun). For a qualified 60-unit pooled position, owner confirms identifiable interests of 25 and 20; remaining 15 stays unassigned, not distributed equally. A succession authorization affecting 10 units of the first interest creates no Book grant, distribution payment or title change without its own receipts. Independently approved restriction remains tied to qualified inherited units. Additional module case: CE82-09 (NotRun): Transfer 30 units from a 100-unit position subject to a separate 80-unit lock. Expected: Reject request; actual holding unchanged and no re-authorized Book access.
