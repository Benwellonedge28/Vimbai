<!-- Separate scheme admin status from reporting grants; planned design only, no implementation claimed. -->

# Ownership

This file owns separate scheme admin status from reporting grants for SchemeState, authority cut and recipient grant.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Suspension or restored state cannot disclose protected output

# Integration

~~~text
Scoped SchemeState, authority cut and recipient grant
   ↓
Separate scheme admin status from reporting grants
   ↓
Authorized suspension review
~~~

# Scalability

Index scoped suspension at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing suspension and history.

# Serialization

Versioned scope, SchemeState, authority cut and recipient grant, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Revoked report recipient receives nothing.
