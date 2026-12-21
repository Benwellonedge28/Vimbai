<!-- Expenditure constraints; planned design only, no implementation claimed. -->

# Ownership

This file owns Expenditure constraints records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Keep phase and Money limits explicit; projected headroom cannot support current approval.

# Integration

~~~text
Authorized plans, versioned model assumptions and independent source evidence
   ↓
Expenditure constraints
   ↓
Authorized scoped administrative and advisory evidence consumers
~~~

# Scalability

Stream scoped source records at pinned cut, reporting incomplete coverage explicitly.

# Determinism

Pin exact values, evidence role, source revision, authorized scope, and deterministic key ordering.

# Resource safety

Use Safe Rust, checked resources and cooperative cancellation; scoped reads never authorize external writes.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, or NotEvaluated.

# Serialization

Version original IDs, exact typed amounts, timestamp roles and outcome qualifiers.

# Testing

**Proposed; NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110. Module-specific expected behavior: Keep phase and Money limits explicit; projected headroom cannot support current approval.
