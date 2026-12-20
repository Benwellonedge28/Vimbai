<!-- Legacy calculation contracts; planned design only, no implementation claimed. -->

# Ownership

This file owns Legacy calculation contracts records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Preserve existing response values while separating fixed/default outputs from evidence-backed calculations.

# Integration

~~~text
Authorized plans, versioned model assumptions and independent source evidence
   ↓
Legacy calculation contracts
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

**Proposed; NotRun.** Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent. Module-specific expected behavior: Preserve existing response values while separating fixed/default outputs from evidence-backed calculations.
