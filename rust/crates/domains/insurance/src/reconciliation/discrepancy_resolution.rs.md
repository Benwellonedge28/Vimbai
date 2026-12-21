<!-- Record mismatch resolution as a scoped proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns record mismatch resolution as a scoped proposal for OriginalDecision and discrepancy evidence.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Candidate does not overwrite historic decisions

# Integration

~~~text
Scoped OriginalDecision and discrepancy evidence
   ↓
Record mismatch resolution as a scoped proposal
   ↓
Authorized discrepancy resolution review
~~~

# Scalability

Page indexed discrepancy resolution records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior discrepancy resolution status and immutable history.

# Serialization

Versioned scope, OriginalDecision and discrepancy evidence, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Lost reply lookup yields original decision once.
