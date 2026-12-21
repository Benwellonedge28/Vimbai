<!-- Separate suggested cause and qualified decision; planned design only, no implementation claimed. -->

# Ownership

This file owns separate suggested cause and qualified decision for CauseHypothesis and owner evidence.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Does not impose user consequences

# Integration

~~~text
Scoped CauseHypothesis and owner evidence
   ↓
Separate suggested cause and qualified decision
   ↓
Authorized risk cause review
~~~

# Scalability

Page indexed risk cause records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior risk cause status and immutable history.

# Serialization

Versioned scope, CauseHypothesis and owner evidence, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Reviewed hypothesis not treatment.
