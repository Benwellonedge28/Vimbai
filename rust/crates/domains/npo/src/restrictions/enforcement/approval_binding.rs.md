<!-- Bind approval to current board and release scope; planned design only, no implementation claimed. -->

# Ownership

This file owns bind approval to current board and release scope for ReleaseOpId, approval and authority edition.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

No old approval reuse for changed authority, no downstream execution

# Integration

~~~text
Scoped ReleaseOpId, approval and authority edition
   ↓
Bind approval to current board and release scope
   ↓
Authorized approval binding review
~~~

# Scalability

Index scoped approval binding at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior approval binding unchanged.

# Serialization

Versioned scope, ReleaseOpId, approval and authority edition, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Former signer request leaves fund unchanged and historical evidence retained.
