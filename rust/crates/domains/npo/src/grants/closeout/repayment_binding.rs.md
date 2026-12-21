<!-- Keep grant closeout pending independent receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns repayment binding scoped administrative evidence and provenance.

# Does not own

This file does not own source data disclosure, operative decisions, fund transfer, legal determinations, accounts or Ledger posting.

# Invariants

A refund request is not a matched repayment; do not move funds, post, or close solely on internal intent

# Integration

~~~text
Qualified GrantCloseoutRef, refundable amount, observed external receipt and separate Ledger outcome
   ↓
Keep grant closeout pending independent receipt
   ↓
Permitted administrative evidence reviewer
~~~

# Scalability

Page authorized scoped repayment binding evidence at one cutoff using explicit budgets.

# Determinism

Freeze stable source identities and independent proof versions; prior recorded state remains reproducible.

# Resource safety

Use safe Rust contracts and synthetic scoped fixtures; no applicant or protected data is copied into review output.

# Errors

UnqualifiedEvidence or ScopeMismatch preserves original evidence and records no new effect.

# Serialization

Versioned opaque scope and GrantCloseoutRef, refundable amount, observed external receipt and separate Ledger outcome; retain source refs rather than protected payload.

# Testing

**Proposed; NotRun.** FS78-08 (NotRun): USD45 refundable without settlement evidence remains open, reserve and refund intent separately visible.
