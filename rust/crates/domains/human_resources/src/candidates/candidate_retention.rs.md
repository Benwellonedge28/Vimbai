<!-- Preserve only minimal candidate retention evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns candidate retention scoped administrative evidence and provenance.

# Does not own

This file does not own source data disclosure, operative decisions, fund transfer, legal determinations, accounts or Ledger posting.

# Invariants

Represent authorization and hold as separate owner proof without disclosing documents, deleting data or asserting legal obligations; revoked consent suppresses new access while prior permitted audit facts remain at the earlier cut

# Integration

~~~text
Qualified SyntheticCandidateRef, opaque document ID, RetentionDecisionRev and active hold
   ↓
Preserve only minimal candidate retention evidence
   ↓
Permitted administrative evidence reviewer
~~~

# Scalability

Page authorized scoped candidate retention evidence at one cutoff using explicit budgets.

# Determinism

Freeze stable source identities and independent proof versions; prior recorded state remains reproducible.

# Resource safety

Use safe Rust contracts and synthetic scoped fixtures; no applicant or protected data is copied into review output.

# Errors

UnqualifiedEvidence or ScopeMismatch preserves original evidence and records no new effect.

# Serialization

Versioned opaque scope and SyntheticCandidateRef, opaque document ID, RetentionDecisionRev and active hold; retain source refs rather than protected payload.

# Testing

**Proposed; NotRun.** HD84-02 (NotRun): Candidate withdraws consent just before a pending disclosure; hold decision remains separately resolved, retain minimal audit flags only and deny all artifact metadata.
