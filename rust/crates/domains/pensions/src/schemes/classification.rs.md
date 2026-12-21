<!-- Keep scheme taxonomy separate from coordinated service; planned design only, no implementation claimed. -->

# Ownership

This file owns keep scheme taxonomy separate from coordinated service for SchemeClass, ProgrammeScope and edition.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Same class never proves intervals may combine

# Integration

~~~text
Scoped SchemeClass, ProgrammeScope and edition
   ↓
Keep scheme taxonomy separate from coordinated service
   ↓
Authorized classification review
~~~

# Scalability

Index scoped classification at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing classification and history.

# Serialization

Versioned scope, SchemeClass, ProgrammeScope and edition, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two six-month sources cannot automatically count 12.
