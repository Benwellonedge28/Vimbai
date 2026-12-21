<!-- Keep declared fixed cost share independent of observed payment; planned design only, no implementation claimed. -->

# Ownership

This file owns copayment scoped administrative evidence and provenance.

# Does not own

This file does not own source data disclosure, operative decisions, fund transfer, legal determinations, accounts or Ledger posting.

# Invariants

This is administrative insurance bookkeeping only. Do not calculate care prerequisites or administer payment. Explicit zero fixed amount is distinct from absent; independently verified received amount never assumed from approved amount

# Integration

~~~text
Qualified CoverageAssessmentRevision, declared fixed amount and currency, approved amount and scoped independent receipt
   ↓
Keep declared fixed cost share independent of observed payment
   ↓
Permitted administrative evidence reviewer
~~~

# Scalability

Page authorized scoped copayment evidence at one cutoff using explicit budgets.

# Determinism

Freeze stable source identities and independent proof versions; prior recorded state remains reproducible.

# Resource safety

Use safe Rust contracts and synthetic scoped fixtures; no applicant or protected data is copied into review output.

# Errors

UnqualifiedEvidence or ScopeMismatch preserves original evidence and records no new effect.

# Serialization

Versioned opaque scope and CoverageAssessmentRevision, declared fixed amount and currency, approved amount and scoped independent receipt; retain source refs rather than protected payload.

# Testing

**Proposed; NotRun.** IPX05 (NotRun): Synthetic USD850 approved and USD300 independently observed; display 300 verified and 550 outstanding, with posting unconfirmed.
