<!-- Link return to original issue; planned design only, no implementation claimed. -->

# Ownership

This file owns link return to original issue for ReturnOp, OriginalIssueRef and quantity.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Only qualification of original issue enables exact basis lookup

# Integration

~~~text
Scoped ReturnOp, OriginalIssueRef and quantity
   ↓
Link return to original issue
   ↓
Authorized return movement view
~~~

# Scalability

Index by scoped return movement key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for return movement.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ReturnOp, OriginalIssueRef and quantity, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Return of two preserves original USD6 and no ledger claim.
