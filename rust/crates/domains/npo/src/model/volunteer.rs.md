<!-- Redact volunteer identifiers from unauthorized reporting; planned design only, no implementation claimed. -->

# Ownership

This file owns redact volunteer identifiers from unauthorized reporting for VolunteerRef, report publication scope and current permission.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Public aggregate release does not disclose identities

# Integration

~~~text
Scoped VolunteerRef, report publication scope and current permission
   ↓
Redact volunteer identifiers from unauthorized reporting
   ↓
Authorized volunteer review
~~~

# Scalability

Index scoped volunteer at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior volunteer unchanged.

# Serialization

Versioned scope, VolunteerRef, report publication scope and current permission, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Revocation blocks person-level export without altering released aggregates.
