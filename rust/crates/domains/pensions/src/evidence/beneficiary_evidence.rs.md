<!-- Check consent at actual disclosure; planned design only, no implementation claimed. -->

# Ownership

This file owns check consent at actual disclosure for ConsentRev and beneficiary evidence scope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Historic consent does not grant revoked user access

# Integration

~~~text
Scoped ConsentRev and beneficiary evidence scope
   ↓
Check consent at actual disclosure
   ↓
Authorized beneficiary evidence review
~~~

# Scalability

Page indexed beneficiary evidence records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior beneficiary evidence status and immutable history.

# Serialization

Versioned scope, ConsentRev and beneficiary evidence scope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Revoked invitation recipient gets no data.
