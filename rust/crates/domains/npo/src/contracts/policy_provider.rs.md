<!-- Resolve governing policy for exact edition; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve governing policy for exact edition for PolicyRef, BoardEdition and effective date.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

No fallback to stale signer authority

# Integration

~~~text
Scoped PolicyRef, BoardEdition and effective date
   ↓
Resolve governing policy for exact edition
   ↓
Authorized policy provider review
~~~

# Scalability

Index scoped policy provider at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior policy provider unchanged.

# Serialization

Versioned scope, PolicyRef, BoardEdition and effective date, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Old approval cannot be used after board removes a signing role.
