<!-- Compare deductions and verified receipts separately; planned design only, no implementation claimed. -->

# Ownership

This file owns compare deductions and verified receipts separately for DeductionCut, FundReceiptRefs and member scope.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No invented balancing receipt

# Integration

~~~text
Scoped DeductionCut, FundReceiptRefs and member scope
   ↓
Compare deductions and verified receipts separately
   ↓
Authorized contribution reconciliation review
~~~

# Scalability

Index scoped contribution reconciliation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing contribution reconciliation and history.

# Serialization

Versioned scope, DeductionCut, FundReceiptRefs and member scope, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 100 deducted 80 confirmed leaves20.
