<!-- Fulfillment measurement; planned design only, no implementation claimed. -->

# Ownership

This file owns Fulfillment measurement evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Count only accepted competent units; maintain disputed and unaccepted quantities separately.

# Integration

~~~text
Original obligation, terms, Accounting or independently observed evidence
   ↓
Fulfillment measurement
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

**Proposed; NotRun.** Accrual and payable overlap (NotRun). Accepted service supports a USD100 accrual. A verified USD80 invoice applies to the same original obligation, leaving USD20 unbilled and USD80 invoiced under approved Accounting treatment, not USD180 owed. Same invoice import replay does not increase either amount. Preserve original journal, use approved reversal/correction linkage and exclude an invoice with wrong supplier or scope. Additional module case: Fulfillment measurement: Accrued USD100 with same-obligation verified invoice USD80 leaves USD20 unbilled, not USD180 owed. Expected for this module: Count only accepted competent units; maintain disputed and unaccepted quantities separately.
