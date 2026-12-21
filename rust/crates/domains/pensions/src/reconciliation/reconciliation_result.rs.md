<!-- Name exact member discrepancies independently; planned design only, no implementation claimed. -->

# Ownership

This file owns name exact member discrepancies independently for ReconciliationId, observed mapping and expected mapping.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No pass from equal totals

# Integration

~~~text
Scoped ReconciliationId, observed mapping and expected mapping
   ↓
Name exact member discrepancies independently
   ↓
Authorized reconciliation result review
~~~

# Scalability

Index scoped reconciliation result at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing reconciliation result and history.

# Serialization

Versioned scope, ReconciliationId, observed mapping and expected mapping, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swapped pair blocks verification.
