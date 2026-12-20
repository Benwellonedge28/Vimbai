<!-- Preserve approval evidence alongside current audience status; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve approval evidence alongside current audience status for ReportApprovalRef and ReaderGrantRev.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Approval no bypass around revoked reader

# Integration

~~~text
Scoped ReportApprovalRef and ReaderGrantRev
   ↓
Preserve approval evidence alongside current audience status
   ↓
Authorized approval reference review
~~~

# Scalability

Page indexed approval reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior approval reference status and immutable history.

# Serialization

Versioned scope, ReportApprovalRef and ReaderGrantRev, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** No title or bytes after revoke.
