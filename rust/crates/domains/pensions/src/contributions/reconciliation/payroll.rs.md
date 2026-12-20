<!-- Tie deductions and fund observations independently; planned design only, no implementation claimed. -->

# Ownership

This file owns tie deductions and fund observations independently for PayrollCut, fund receipt and MemberRef.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Payroll deduction cannot serve as fund receipt

# Integration

~~~text
Scoped PayrollCut, fund receipt and MemberRef
   ↓
Tie deductions and fund observations independently
   ↓
Authorized payroll view
~~~

# Scalability

Read scoped payroll by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding payroll state.

# Serialization

Versioned scope, PayrollCut, fund receipt and MemberRef, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD100 payroll deduction matches only USD80 verified.
