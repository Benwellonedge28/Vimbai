<!-- Keep ceded assessment classified as such; planned design only, no implementation claimed. -->

# Ownership

This file owns keep ceded assessment classified as such for GrossClaimId, CededCut and observed recovery status.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Assessment does not mean confirmed cash

# Integration

~~~text
Scoped GrossClaimId, CededCut and observed recovery status
   ↓
Keep ceded assessment classified as such
   ↓
Authorized reinsurance query review
~~~

# Scalability

Index scoped reinsurance query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing reinsurance query and history.

# Serialization

Versioned scope, GrossClaimId, CededCut and observed recovery status, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 100 gross and 30 assessed recovery remain separate.
