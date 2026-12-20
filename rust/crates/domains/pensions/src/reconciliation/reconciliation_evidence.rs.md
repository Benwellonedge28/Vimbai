<!-- Preserve each proof and original result cut; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve each proof and original result cut for OriginalOpId, source digest and member ID proof.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No duplicated evidence effects on retry

# Integration

~~~text
Scoped OriginalOpId, source digest and member ID proof
   ↓
Preserve each proof and original result cut
   ↓
Authorized reconciliation evidence review
~~~

# Scalability

Page indexed reconciliation evidence records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior reconciliation evidence status and immutable history.

# Serialization

Versioned scope, OriginalOpId, source digest and member ID proof, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Lost reply resolves existing allocation once.
