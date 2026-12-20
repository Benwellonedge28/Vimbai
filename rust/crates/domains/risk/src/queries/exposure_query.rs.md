<!-- Return separately denominated exposures; planned design only, no implementation claimed. -->

# Ownership

This file owns return separately denominated exposures for ExposureCut, currencies and qualified conversion refs.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not treat missing FX as parity

# Integration

~~~text
Scoped ExposureCut, currencies and qualified conversion refs
   ↓
Return separately denominated exposures
   ↓
Authorized exposure query review
~~~

# Scalability

Index scoped exposure query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing exposure query and history.

# Serialization

Versioned scope, ExposureCut, currencies and qualified conversion refs, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD100 and EUR100 remain separate.
