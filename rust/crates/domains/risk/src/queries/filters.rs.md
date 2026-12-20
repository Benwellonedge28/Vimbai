<!-- Scope report query before filtering by metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns scope report query before filtering by metadata for CurrentRecipientGrant, allowed risk scope and filter.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not leak titles or hit count to revoked recipient

# Integration

~~~text
Scoped CurrentRecipientGrant, allowed risk scope and filter
   ↓
Scope report query before filtering by metadata
   ↓
Authorized filters review
~~~

# Scalability

Index scoped filters at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing filters and history.

# Serialization

Versioned scope, CurrentRecipientGrant, allowed risk scope and filter, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Revocation gives no searchable record.
