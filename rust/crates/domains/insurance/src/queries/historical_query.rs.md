<!-- Read historical evidence by original linkage; planned design only, no implementation claimed. -->

# Ownership

This file owns read historical evidence by original linkage for ClaimScope, recorded cut and beneficiary identity refs.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No use of latest beneficiary to backfill

# Integration

~~~text
Scoped ClaimScope, recorded cut and beneficiary identity refs
   ↓
Read historical evidence by original linkage
   ↓
Authorized historical query review
~~~

# Scalability

Index scoped historical query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing historical query and history.

# Serialization

Versioned scope, ClaimScope, recorded cut and beneficiary identity refs, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swapped holder at import cannot rewrite historical record.
