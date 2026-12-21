<!-- Separate employer deductions and fund receipt proof; planned design only, no implementation claimed. -->

# Ownership

This file owns separate employer deductions and fund receipt proof for DeductionRef, ReceiptID and BookId.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Substitute document does not prove settlement

# Integration

~~~text
Scoped DeductionRef, ReceiptID and BookId
   ↓
Separate employer deductions and fund receipt proof
   ↓
Authorized contribution evidence review
~~~

# Scalability

Page indexed contribution evidence records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior contribution evidence status and immutable history.

# Serialization

Versioned scope, DeductionRef, ReceiptID and BookId, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 100 deducted80 confirmed20 outstanding.
