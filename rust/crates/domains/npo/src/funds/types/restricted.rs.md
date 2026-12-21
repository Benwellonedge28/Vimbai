<!-- Require explicit restrictions for scoped eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns require explicit restrictions for scoped eligibility for FundVersion, RestrictionRef and exact observed balance.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

No using another programme's restrictions or amount

# Integration

~~~text
Scoped FundVersion, RestrictionRef and exact observed balance
   ↓
Require explicit restrictions for scoped eligibility
   ↓
Authorized restricted review
~~~

# Scalability

Index scoped restricted at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior restricted unchanged.

# Serialization

Versioned scope, FundVersion, RestrictionRef and exact observed balance, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** USD70 commitment leaves USD30 for programme A, none B.
