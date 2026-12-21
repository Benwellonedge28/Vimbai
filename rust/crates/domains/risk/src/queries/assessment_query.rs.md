<!-- Report evidence gaps without completing assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns report evidence gaps without completing assessment for AssessmentRef, authorized reader and completeness cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Missing source response is not inferred pass

# Integration

~~~text
Scoped AssessmentRef, authorized reader and completeness cut
   ↓
Report evidence gaps without completing assessment
   ↓
Authorized assessment query review
~~~

# Scalability

Index scoped assessment query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing assessment query and history.

# Serialization

Versioned scope, AssessmentRef, authorized reader and completeness cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Incomplete survey status visible.
