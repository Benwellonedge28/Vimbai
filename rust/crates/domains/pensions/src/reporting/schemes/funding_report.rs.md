<!-- Use observed returns rather than projected rows; planned design only, no implementation claimed. -->

# Ownership

This file owns use observed returns rather than projected rows for FundingCut and actual/expected evidence flags.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Expected25 not actual

# Integration

~~~text
Scoped FundingCut and actual/expected evidence flags
   ↓
Use observed returns rather than projected rows
   ↓
Authorized funding report review
~~~

# Scalability

Page indexed funding report records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior funding report status and immutable history.

# Serialization

Versioned scope, FundingCut and actual/expected evidence flags, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 1000 actual confirmed with zero no change.
