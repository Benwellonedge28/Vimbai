<!-- Keep gross and ceded coverage separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep gross and ceded coverage separate for CoverageCut, gross decision and approved ceded ratio.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No netting gross or recognizing receipts without proof

# Integration

~~~text
Scoped CoverageCut, gross decision and approved ceded ratio
   ↓
Keep gross and ceded coverage separate
   ↓
Authorized reinsurance policy review
~~~

# Scalability

Index scoped reinsurance policy at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing reinsurance policy and history.

# Serialization

Versioned scope, CoverageCut, gross decision and approved ceded ratio, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Gross100 and assessed30 ceded stay separate.
