<!-- Scope names independent from stable identities; planned design only, no implementation claimed. -->

# Ownership

This file owns scope names independent from stable identities for IssuerId, HolderId and ClassId.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Display names and class labels are not authorization keys

# Integration

~~~text
Scoped IssuerId, HolderId and ClassId
   ↓
Scope names independent from stable identities
   ↓
Authorized identifiers review
~~~

# Scalability

Index scoped identifiers at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior identifiers unchanged.

# Serialization

Versioned scope, IssuerId, HolderId and ClassId, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Same name and label never unify unrelated original positions.
