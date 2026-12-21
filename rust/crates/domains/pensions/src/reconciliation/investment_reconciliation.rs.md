<!-- Freeze actual and projected returns independently; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze actual and projected returns independently for OpeningCut, approved evidence of realized return and forecast.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Forecast25 not added to actual0

# Integration

~~~text
Scoped OpeningCut, approved evidence of realized return and forecast
   ↓
Freeze actual and projected returns independently
   ↓
Authorized investment reconciliation review
~~~

# Scalability

Index scoped investment reconciliation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing investment reconciliation and history.

# Serialization

Versioned scope, OpeningCut, approved evidence of realized return and forecast, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Actual basis 1000 remaining.
