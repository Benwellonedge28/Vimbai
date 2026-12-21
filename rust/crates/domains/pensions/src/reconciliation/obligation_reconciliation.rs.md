<!-- Read effective benefit obligation separately from posted amount; planned design only, no implementation claimed. -->

# Ownership

This file owns read effective benefit obligation separately from posted amount for AwardCut and independent settlement coverage.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Posting already made cannot clear payable

# Integration

~~~text
Scoped AwardCut and independent settlement coverage
   ↓
Read effective benefit obligation separately from posted amount
   ↓
Authorized obligation reconciliation review
~~~

# Scalability

Index scoped obligation reconciliation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing obligation reconciliation and history.

# Serialization

Versioned scope, AwardCut and independent settlement coverage, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 20 remains after 40 observed of 60.
