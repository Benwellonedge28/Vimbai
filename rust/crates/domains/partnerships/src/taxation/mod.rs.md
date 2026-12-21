# Ownership

This file owns the taxation module surface contract for Partnerships `taxation`. The planned target `src/taxation/mod.rs` appears in the [pinned master](../../PARTNERSHIPS-DESIGN.md) at source line 1870.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Allocation uses closed period scope, approved ratios and explicit residual beneficiary or review policy. Do not overwrite a read source or infer statutory treatment. Expose the mapped local interfaces: `capital_gain_binding.rs`, `cross_border_tax_binding.rs`, `partner_remuneration_binding.rs`, `partner_tax_reference.rs`, `partnership_tax_context.rs`, `pass_through_tax_binding.rs`, `profit_allocation_binding.rs`, `tax_reconciliation.rs`, `tax_reporting_binding.rs`, `withholding_tax_binding.rs`. Merely importing the module performs no persistence, notification or payment.

Expose separately typed supplied gain, allocation, withholding and reconciliation observations with the original scoped basis; merely loading the facade cannot infer a tax liability.

# Integration

```text
approved prior-period figures and ratio edition
   ↓
taxation module surface
   ↓
Accounting recognition and partner statements
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible taxation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisNotApproved`, `AllocationOutOfBalance`, `JurisdictionUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `period_ref`, `allocation_edition`, `input_receipt_refs`, `residual_rule`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A report reads allocation USD35, withheld observation USD8 and absent remittance; each appears under its own evidence status and no filing, receipt or liability is inferred.

Apply [P03](../../PARTNERSHIPS-ACCEPTANCE-165.md#p03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
