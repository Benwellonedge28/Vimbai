<!-- Keep synthetic scenarios separate by denomination; planned design only, no implementation claimed. -->

# Ownership

This file owns keep synthetic scenarios separate by denomination for ScenarioCut, Scope and AmountUnits.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not merge USD/EUR or claim actual loss

# Integration

~~~text
Scoped ScenarioCut, Scope and AmountUnits
   ↓
Keep synthetic scenarios separate by denomination
   ↓
Authorized stress testing report review
~~~

# Scalability

Index scoped stress testing report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing stress testing report and history.

# Serialization

Versioned scope, ScenarioCut, Scope and AmountUnits, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Distinct exposure scenarios remain separate.
