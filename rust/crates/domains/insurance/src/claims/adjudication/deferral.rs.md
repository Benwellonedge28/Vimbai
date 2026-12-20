<!-- Defer unresolved candidate with reason; planned design only, no implementation claimed. -->

# Ownership

This file owns defer unresolved candidate with reason for ClaimId and conflicting evidence IDs.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Deferral not denial, cash payment or adverse automatic action

# Integration

~~~text
Scoped ClaimId and conflicting evidence IDs
   ↓
Defer unresolved candidate with reason
   ↓
Authorized deferral review
~~~

# Scalability

Index scoped deferral at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original deferral state unchanged.

# Serialization

Versioned scope, ClaimId and conflicting evidence IDs, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Opposite threshold reports preserve candidate status without payable.
