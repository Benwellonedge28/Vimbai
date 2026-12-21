<!-- Cash pool; planned design only, no implementation claimed. -->

# Ownership

This file owns Cash pool records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Separate legally scoped participant holdings from notional total; group balance is neither transferable nor spendable by default.

# Integration

~~~text
Scoped positions, defined model assumptions and qualified observations
   ↓
Cash pool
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

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available. Module-specific expected behavior: Separate legally scoped participant holdings from notional total; group balance is neither transferable nor spendable by default.
