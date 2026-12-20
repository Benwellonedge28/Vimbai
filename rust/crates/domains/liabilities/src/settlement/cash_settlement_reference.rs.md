<!-- Cash settlement reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Cash settlement reference evidence projection and qualification only.

# Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

# Invariants

Require independent Banking/Payments proof for original leg rather than generated journal.

# Integration

~~~text
Original obligation, terms, Accounting or independently observed evidence
   ↓
Cash settlement reference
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

**Proposed; NotRun.** Settlement and lost reply (NotRun). For USD1,000 principal plus USD70 separate eligible charges, observe actual USD240 paid. Before allocation the liability component outcome remains unapplied. Approved allocation of USD200 principal and USD40 eligible charges yields USD800 and USD30 remaining respectively. Replaying original receipt after a lost reply applies no second effect; replacing its currency/recipient conflicts. Ledger posting remains unconfirmed until its original receipt is matched. Additional module case: CE82-03 (NotRun): Allocate USD 100 confirmed repayment under terms allocating 10 fee, 20 interest and 70 principal. Expected: Record 30 combined charges and exactly 70 principal reduction under distinct legs. CE82-15 (NotRun): Read a legacy debenture row marked paid with generated journal but no funding or ledger confirmation. Expected: Show legacy paid separately; do not certify observed or posted.
