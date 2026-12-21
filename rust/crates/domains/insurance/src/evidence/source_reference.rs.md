<!-- Preserve independent unresolved observations; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve independent unresolved observations for SourceId, ThresholdCut and evidence digest.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Conflicting facts cannot be replaced by current preferred label

# Integration

~~~text
Scoped SourceId, ThresholdCut and evidence digest
   ↓
Preserve independent unresolved observations
   ↓
Authorized source reference review
~~~

# Scalability

Index scoped source reference at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing source reference and history.

# Serialization

Versioned scope, SourceId, ThresholdCut and evidence digest, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Values straddling threshold retain both sources.
