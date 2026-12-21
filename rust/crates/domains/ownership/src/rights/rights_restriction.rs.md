<!-- Apply restriction only to qualified extent; planned design only, no implementation claimed. -->

# Ownership

This file owns apply restriction only to qualified extent for RestrictionRef, exact inherited units and owner approval.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

No blanket application to entire pooled position

# Integration

~~~text
Scoped RestrictionRef, exact inherited units and owner approval
   ↓
Apply restriction only to qualified extent
   ↓
Authorized rights restriction review
~~~

# Scalability

Index scoped rights restriction at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior rights restriction unchanged.

# Serialization

Versioned scope, RestrictionRef, exact inherited units and owner approval, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Approved restriction touches ten units but not unrelated interests.
