# Ownership

This file owns the withholding tax binding contract for Partnerships `taxation`. The planned target `src/taxation/withholding_tax_binding.rs` appears in the [pinned master](../../PARTNERSHIPS-DESIGN.md) at source line 1875.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Allocation uses closed period scope, approved ratios and explicit residual beneficiary or review policy. Do not overwrite a read source or infer statutory treatment. For withholding tax binding, pin the taxation record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

A withholding record observation and a remittance receipt are independently identified and neither implies the other.

# Integration

```text
approved prior-period figures and ratio edition
   ↓
withholding tax binding
   ↓
Accounting recognition and partner statements
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible withholding tax binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisNotApproved`, `AllocationOutOfBalance`, `JurisdictionUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `period_ref`, `allocation_edition`, `input_receipt_refs`, `residual_rule`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Supplied withholding observation USD8 has no receipt; the recorded USD8 remains separate from confirmed remittance.

Apply [P03](../../PARTNERSHIPS-ACCEPTANCE-165.md#p03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
