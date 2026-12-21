<!-- Accept administrative draft envelope only; planned design only, no implementation claimed. -->

# Ownership

This file owns accept administrative draft envelope only for ApplicationId, applicant scope and authority.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

No policy issuance or access effect from intake

# Integration

~~~text
Scoped ApplicationId, applicant scope and authority
   ↓
Accept administrative draft envelope only
   ↓
Authorized application view
~~~

# Scalability

Read scoped application by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding application state.

# Serialization

Versioned scope, ApplicationId, applicant scope and authority, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Cross-Book actor cannot add application.
