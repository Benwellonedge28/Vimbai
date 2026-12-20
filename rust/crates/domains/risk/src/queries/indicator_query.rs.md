<!-- Read indicator and action progress independently; planned design only, no implementation claimed. -->

# Ownership

This file owns read indicator and action progress independently for IndicatorRef, risk cut and result statuses.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No automatic response on query

# Integration

~~~text
Scoped IndicatorRef, risk cut and result statuses
   ↓
Read indicator and action progress independently
   ↓
Authorized indicator query review
~~~

# Scalability

Index scoped indicator query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing indicator query and history.

# Serialization

Versioned scope, IndicatorRef, risk cut and result statuses, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Indicator reviewed, no treatment completion proof.
