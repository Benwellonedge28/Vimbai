<!-- Match payroll deduction evidence to fund owner refs; planned design only, no implementation claimed. -->

# Ownership

This file owns match payroll deduction evidence to fund owner refs for PayrollBatchRef, scoped member and fund receipt.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Payroll marked complete not fund received

# Integration

~~~text
Scoped PayrollBatchRef, scoped member and fund receipt
   ↓
Match payroll deduction evidence to fund owner refs
   ↓
Authorized payroll reconciliation review
~~~

# Scalability

Index scoped payroll reconciliation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing payroll reconciliation and history.

# Serialization

Versioned scope, PayrollBatchRef, scoped member and fund receipt, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD80 confirmed against100 deduction.
