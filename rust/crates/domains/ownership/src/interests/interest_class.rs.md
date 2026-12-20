<!-- Scope class admission to issuer edition; planned design only, no implementation claimed. -->

# Ownership

This file owns scope class admission to issuer edition for InterestClassId, IssuerRef and terms revision.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Do not compare class labels without stable owner scope

# Integration

~~~text
Scoped InterestClassId, IssuerRef and terms revision
   ↓
Scope class admission to issuer edition
   ↓
Authorized interest class review
~~~

# Scalability

Index scoped interest class at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior interest class unchanged.

# Serialization

Versioned scope, InterestClassId, IssuerRef and terms revision, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Two unrelated issuers may hold the same class label separately.
