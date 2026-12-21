<!-- Show exact settlement coverage and unresolved remainder; planned design only, no implementation claimed. -->

# Ownership

This file owns show exact settlement coverage and unresolved remainder for BenefitId, independent receipts and approval cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Posting receipt cannot cover missing payment

# Integration

~~~text
Scoped BenefitId, independent receipts and approval cut
   ↓
Show exact settlement coverage and unresolved remainder
   ↓
Authorized benefit reconciliation review
~~~

# Scalability

Index scoped benefit reconciliation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing benefit reconciliation and history.

# Serialization

Versioned scope, BenefitId, independent receipts and approval cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 60 approved after40 observed leaves20 open.
