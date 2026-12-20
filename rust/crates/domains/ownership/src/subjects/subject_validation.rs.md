<!-- Check issuer context before subject lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns check issuer context before subject lookup for ScopedSubjectId,IssuerRef and authorization revision.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Foreign approval cannot qualify local subject mutation

# Integration

~~~text
Scoped ScopedSubjectId,IssuerRef and authorization revision
   ↓
Check issuer context before subject lookup
   ↓
Authorized subject validation review
~~~

# Scalability

Index scoped subject validation at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior subject validation unchanged.

# Serialization

Versioned scope, ScopedSubjectId,IssuerRef and authorization revision, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Other issuer's same-name record remains undisclosed.
