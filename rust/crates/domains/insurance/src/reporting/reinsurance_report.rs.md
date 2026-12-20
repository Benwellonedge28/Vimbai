<!-- Present gross amount assessed recovery and actual cash distinctly; planned design only, no implementation claimed. -->

# Ownership

This file owns present gross amount assessed recovery and actual cash distinctly for GrossClaimRef, CededBasis and cash proof.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Assessments do not confirm cash recovery

# Integration

~~~text
Scoped GrossClaimRef, CededBasis and cash proof
   ↓
Present gross amount assessed recovery and actual cash distinctly
   ↓
Authorized reinsurance report review
~~~

# Scalability

Index scoped reinsurance report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing reinsurance report and history.

# Serialization

Versioned scope, GrossClaimRef, CededBasis and cash proof, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 100 remains gross, assessed30 is noncash until receipt.
