<!-- Keep intended applicability vs approved evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns keep intended applicability vs approved evidence for PlanScope and ApprovalRef.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Configured rule no authority to grant or find

# Integration

~~~text
Scoped PlanScope and ApprovalRef
   ↓
Keep intended applicability vs approved evidence
   ↓
Authorized applicability configuration review
~~~

# Scalability

Page indexed applicability configuration records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior applicability configuration status and immutable history.

# Serialization

Versioned scope, PlanScope and ApprovalRef, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Absent approval and date blocks.
