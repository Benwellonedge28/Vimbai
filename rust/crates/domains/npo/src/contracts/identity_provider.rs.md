<!-- Request minimum identity facets for purpose; planned design only, no implementation claimed. -->

# Ownership

This file owns request minimum identity facets for purpose for SubjectRef, disclosure proof and purpose cut.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Current revocation supersedes report-generation authority

# Integration

~~~text
Scoped SubjectRef, disclosure proof and purpose cut
   ↓
Request minimum identity facets for purpose
   ↓
Authorized identity provider review
~~~

# Scalability

Index scoped identity provider at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior identity provider unchanged.

# Serialization

Versioned scope, SubjectRef, disclosure proof and purpose cut, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Authorized aggregate survives but identity output refused.
