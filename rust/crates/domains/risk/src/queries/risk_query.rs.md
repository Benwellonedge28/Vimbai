<!-- Filter risk records only within permitted Book; planned design only, no implementation claimed. -->

# Ownership

This file owns filter risk records only within permitted book for ScopedRiskId and viewer context.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Never inspect foreign threshold through lookup

# Integration

~~~text
Scoped ScopedRiskId and viewer context
   ↓
Filter risk records only within permitted Book
   ↓
Authorized risk query review
~~~

# Scalability

Index scoped risk query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing risk query and history.

# Serialization

Versioned scope, ScopedRiskId and viewer context, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Identical value in different Book not joined.
