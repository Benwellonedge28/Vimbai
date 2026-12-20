<!-- Actuarial provider; planned design only, no implementation claimed. -->

# Ownership

This file owns Actuarial provider evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Read existing request evidence for qualified aggregate result and limitations; unknown/unimplemented provider remains explicit.

# Integration

~~~text
Original obligation, terms, Accounting or independently observed evidence
   ↓
Actuarial provider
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

**Proposed; NotRun.** Offline and cutoff (NotRun). Capture a candidate settlement offline with cached policy and rate revision 4; owner withdraws authority before reconnect at revision 5. Do not mutate authoritative liability or mark payment verified; retain provisional state and rejection evidence. A second operation with a known prior commit but delayed notification resolves original ID without new effect. Preserve report view when a later correction is backdated. Additional module case: Actuarial provider: Revocation during offline recovery retains observation but no authoritative change. Expected for this module: Read existing request evidence for qualified aggregate result and limitations; unknown/unimplemented provider remains explicit.
