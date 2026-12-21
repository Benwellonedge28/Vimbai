<!-- Bind interest to subject object and issuer; planned design only, no implementation claimed. -->

# Ownership

This file owns bind interest to subject object and issuer for OwnershipKey, role evidence and source cut.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Record interest without granting title transitions or membership

# Integration

~~~text
Scoped OwnershipKey, role evidence and source cut
   ↓
Bind interest to subject object and issuer
   ↓
Authorized ownership interest review
~~~

# Scalability

Index scoped ownership interest at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior ownership interest unchanged.

# Serialization

Versioned scope, OwnershipKey, role evidence and source cut, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Foreign Book grant does not qualify changing local interest.
