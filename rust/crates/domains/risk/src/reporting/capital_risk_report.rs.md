<!-- Display compatible denomination blocks; planned design only, no implementation claimed. -->

# Ownership

This file owns display compatible denomination blocks for CapitalEvidence, CurrencyIds and FX status.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No synthetic total from USD and EUR

# Integration

~~~text
Scoped CapitalEvidence, CurrencyIds and FX status
   ↓
Display compatible denomination blocks
   ↓
Authorized capital risk report review
~~~

# Scalability

Index scoped capital risk report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing capital risk report and history.

# Serialization

Versioned scope, CapitalEvidence, CurrencyIds and FX status, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD100/EUR100 separate unconverted.
