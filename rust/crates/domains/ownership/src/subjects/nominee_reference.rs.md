<!-- Keep nominee role separate from beneficial attribution; planned design only, no implementation claimed. -->

# Ownership

This file owns keep nominee role separate from beneficial attribution for NomineeRef, mandate cut and position scope.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Nominee label does not allocate a beneficial share

# Integration

~~~text
Scoped NomineeRef, mandate cut and position scope
   ↓
Keep nominee role separate from beneficial attribution
   ↓
Authorized nominee reference review
~~~

# Scalability

Index scoped nominee reference at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior nominee reference unchanged.

# Serialization

Versioned scope, NomineeRef, mandate cut and position scope, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Unassigned fifteen remains unassigned without named proof.
