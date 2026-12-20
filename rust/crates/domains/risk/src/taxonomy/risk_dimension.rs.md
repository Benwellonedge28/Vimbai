<!-- Keep exposure dimensions compatible before comparing; planned design only, no implementation claimed. -->

# Ownership

This file owns keep exposure dimensions compatible before comparing for DimensionId, UnitScope and qualified denomination.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Unlike money currencies not added by default

# Integration

~~~text
Scoped DimensionId, UnitScope and qualified denomination
   ↓
Keep exposure dimensions compatible before comparing
   ↓
Authorized risk dimension review
~~~

# Scalability

Index scoped risk dimension at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing risk dimension and history.

# Serialization

Versioned scope, DimensionId, UnitScope and qualified denomination, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD100 and EUR100 remain separate.
