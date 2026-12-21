<!-- Report utilization only for compatible amounts; planned design only, no implementation claimed. -->

# Ownership

This file owns report utilization only for compatible amounts for ExposureMeasureCut, denomination and eligible limit.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Missing FX basis means no combined percentage

# Integration

~~~text
Scoped ExposureMeasureCut, denomination and eligible limit
   ↓
Report utilization only for compatible amounts
   ↓
Authorized limit utilization review
~~~

# Scalability

Index scoped limit utilization at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing limit utilization and history.

# Serialization

Versioned scope, ExposureMeasureCut, denomination and eligible limit, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD and EUR utilisation displayed separately.
