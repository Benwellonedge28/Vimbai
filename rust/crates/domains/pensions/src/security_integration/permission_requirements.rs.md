# Ownership

This file owns the permission requirements contract for Pensions `security_integration`. The planned target `src/security_integration/permission_requirements.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 2057.

Exact planned placement: [pinned master](../../PENSIONS-DESIGN.md) at source line 2057; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. For permission requirements, pin the security integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Reconciliation rule: The passive requirement-reference descriptor preserves supplied policy-document identity, edition and scope label independently from any observed decision; does not evaluate permissions.

# Integration

```text
scoped member and scheme records
   ↓
permission requirements
   ↓
authorized statement review and delivery
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible permission requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EditionChanged`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A mock pension report request references requirement document P2 edition 3; decision evidence absent, read P2 edition 3 and decision unknown with no disclosure.

Apply [P07](../../PENSIONS-ACCEPTANCE-164.md#p07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
