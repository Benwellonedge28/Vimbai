<!-- Interest allocation inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns Interest allocation inputs records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Keep daily balance basis and allocation denominator in original currencies; do not treat estimate as credit.

# Integration

~~~text
Scoped positions, defined model assumptions and qualified observations
   ↓
Interest allocation inputs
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

**Proposed; NotRun.** USD 100 plus EUR 100 remain separate unless the intended view has a qualified rate of 1.20 USD/EUR; then USD 220 is a view only, not a conversion or hedge. Module-specific expected behavior: Keep daily balance basis and allocation denominator in original currencies; do not treat estimate as credit.
