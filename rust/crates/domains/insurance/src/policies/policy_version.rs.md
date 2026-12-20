<!-- Keep offer and active policy versions independent; planned design only, no implementation claimed. -->

# Ownership

This file owns keep offer and active policy versions independent for QuoteCut, active policy edition and recorded date.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Repricing cannot update historical quote

# Integration

~~~text
Scoped QuoteCut, active policy edition and recorded date
   ↓
Keep offer and active policy versions independent
   ↓
Authorized policy version review
~~~

# Scalability

Index scoped policy version at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing policy version and history.

# Serialization

Versioned scope, QuoteCut, active policy edition and recorded date, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Original USD100 quote remains unchanged.
