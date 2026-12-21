<!-- Reconstruct claim history by original identity map; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstruct claim history by original identity map for RecordedCut and scoped claimant/beneficiary relationships.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Historical values alone may not validate changed identities

# Integration

~~~text
Scoped RecordedCut and scoped claimant/beneficiary relationships
   ↓
Reconstruct claim history by original identity map
   ↓
Authorized historical reconstruction review
~~~

# Scalability

Index scoped historical reconstruction at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing historical reconstruction and history.

# Serialization

Versioned scope, RecordedCut and scoped claimant/beneficiary relationships, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swap of claim beneficiaries blocks reconstruction qualification.
