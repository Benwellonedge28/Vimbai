<!-- Cheque reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Cheque reference records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Combine qualified issuer account, original serial and source namespace; no serial-only link.

# Integration

~~~text
Qualified original statement or observation, reviewed metadata and scoped authority
   ↓
Cheque reference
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

**Proposed; NotRun.** Two Books contain the same masked display account and provider name. Neither mapping can resolve through the other Book; account rename preserves prior linkage. Module-specific expected behavior: Combine qualified issuer account, original serial and source namespace; no serial-only link.
