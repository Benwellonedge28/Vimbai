<!-- Read scoped proposed headroom claim without effect; planned design only, no implementation claimed. -->

# Ownership

This file owns read scoped proposed headroom claim without effect for CandidateLimitRef, Book and current authority.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Preview never creates reservation or action

# Integration

~~~text
Scoped CandidateLimitRef, Book and current authority
   ↓
Read scoped proposed headroom claim without effect
   ↓
Authorized limit reservation review
~~~

# Scalability

Index scoped limit reservation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing limit reservation and history.

# Serialization

Versioned scope, CandidateLimitRef, Book and current authority, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Foreign context correctly refuses candidate.
