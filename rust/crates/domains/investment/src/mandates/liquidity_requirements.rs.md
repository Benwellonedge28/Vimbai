<!-- Liquidity requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns Liquidity requirements records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Pin eligible horizons and covered liquidity class; refuse unknown as meeting requirement. An authorized policy-reference observation does not grant an order path; omitted applicable limit stays unresolved.

# Integration

~~~text
Qualified investment identity, relevant dated owner data, existing measurement or scenario evidence
   ↓
Liquidity requirements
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

**Proposed; NotRun.** **Risk, mandate and hypothetical proposals (NotRun).** For a fully covered same-basis portfolio value USD100 with USD35 scoped issuer exposure, compare with an authorized 30% concentration limit and flag breach. A synthetic stress or rebalance outcome stays a proposal. Infeasible constraints produce Infeasible; no proposed or approved outcome can submit an order. Missing denominator leaves qualification unresolved. Module-specific expected behavior: Pin eligible horizons and covered liquidity class; refuse unknown as meeting requirement. An authorized policy-reference observation does not grant an order path; omitted applicable limit stays unresolved.
