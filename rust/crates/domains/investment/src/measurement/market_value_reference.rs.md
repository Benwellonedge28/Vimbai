<!-- Market value reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Market value reference records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Require versioned market quote, as-of time, freshness and position scope; price alone does not establish ownership. Replace one valuation observation with a same-value unverified item and hold qualification.

# Integration

~~~text
Qualified investment identity, relevant dated owner data, existing measurement or scenario evidence
   ↓
Market value reference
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

**Proposed; NotRun.** **Return and exposure coverage (NotRun).** Replay legacy advisory response with fixed 8% fund return and 2% tracking error unchanged. It does not qualify as measured. Qualified case: beginning fair value USD100, independently confirmed end USD110, no flows, same currency and approved period method yields 10%; removing end evidence yields unavailable, not 8%, 0% or 10%. Holding ZWG with no valid FX is shown separately rather than combined. Module-specific expected behavior: Require versioned market quote, as-of time, freshness and position scope; price alone does not establish ownership. Replace one valuation observation with a same-value unverified item and hold qualification.
