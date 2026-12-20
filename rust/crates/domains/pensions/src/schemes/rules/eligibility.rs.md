<!-- Check qualifying service without assuming aggregation; planned design only, no implementation claimed. -->

# Ownership

This file owns check qualifying service without assuming aggregation for ProgrammeId, exact interval and coordination edition.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Unqualified duplicate interval cannot determine award

# Integration

~~~text
Scoped ProgrammeId, exact interval and coordination edition
   ↓
Check qualifying service without assuming aggregation
   ↓
Authorized eligibility review
~~~

# Scalability

Index scoped eligibility at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing eligibility and history.

# Serialization

Versioned scope, ProgrammeId, exact interval and coordination edition, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two six-month intervals remain separately sourced.
