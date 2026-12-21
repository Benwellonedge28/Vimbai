<!-- Expose matched decision evidence on read; planned design only, no implementation claimed. -->

# Ownership

This file owns expose matched decision evidence on read for ApprovalRef, qualifying decision owner and ClaimId.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Evidence read cannot issue settlement

# Integration

~~~text
Scoped ApprovalRef, qualifying decision owner and ClaimId
   ↓
Expose matched decision evidence on read
   ↓
Authorized approval review
~~~

# Scalability

Index scoped approval at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original approval state unchanged.

# Serialization

Versioned scope, ApprovalRef, qualifying decision owner and ClaimId, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Approved 80 and independently confirmed 30 leave 50 unpaid.
