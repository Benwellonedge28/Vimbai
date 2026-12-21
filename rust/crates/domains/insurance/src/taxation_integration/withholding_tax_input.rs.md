# Ownership

This file owns the withholding tax input contract for Insurance `taxation_integration`. The planned target `src/taxation_integration/withholding_tax_input.rs` appears in the [pinned master](../../INSURANCE-DESIGN.md) at source line 1018.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Independently qualify disclosure, recognition, posting and delivery; prohibit inferred authorization or fabricated compliance status. For withholding tax input, pin the taxation integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

A withholding input retains original payment-observation linkage and supplied rule version without asserting remittance.

# Integration

```text
authorized business facts and signed-off policy references
   ↓
withholding tax input
   ↓
scoped reporting and Accounting intake
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible withholding tax input work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `UnverifiedEffect`, `ApprovalStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_edition`, `disclosure_scope`, `approval_ref`, `recognition_candidate_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic withheld amount USD8 has no remittance observation; it remains withheld evidence only and no settlement is generated.

Apply [I07](../../INSURANCE-ACCEPTANCE-164.md#i07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
