<!-- Counterparty exposure; planned design only, no implementation claimed. -->

# Ownership

This file owns Counterparty exposure records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Use stable authority and qualified restriction/netting decision; no unverified netting. Remove qualifying denominator evidence and rerun without changing observed position identities.

# Integration

~~~text
Qualified investment identity, relevant dated owner data, existing measurement or scenario evidence
   ↓
Counterparty exposure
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

**Proposed; NotRun.** **Risk, mandate and hypothetical proposals (NotRun).** For a fully covered same-basis portfolio value USD100 with USD35 scoped issuer exposure, compare with an authorized 30% concentration limit and flag breach. A synthetic stress or rebalance outcome stays a proposal. Infeasible constraints produce Infeasible; no proposed or approved outcome can submit an order. Missing denominator leaves qualification unresolved. Module-specific expected behavior: Use stable authority and qualified restriction/netting decision; no unverified netting. Remove qualifying denominator evidence and rerun without changing observed position identities.
