# Ownership

This file owns the actuarial anonymisation contract for Pensions `privacy`. The planned target `src/privacy/actuarial_anonymisation.rs` appears in the [pinned master](../../PENSIONS-DESIGN.md) at source line 2076.

Exact repository placement verified against pinned master line 2076; planned design only, not implementation evidence.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. For actuarial anonymisation, pin the privacy record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Reconciliation rule: Keep an opaque externally approved aggregate-release reference and edition as administrative evidence only; do not perform anonymisation or process personal attributes.

# Integration

```text
scoped member and scheme records
   ↓
actuarial anonymisation
   ↓
authorized statement review and delivery
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible actuarial anonymisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EditionChanged`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic aggregate report has release reference edition A, followed by externally supplied withdrawn status B before delivery; preserve A as historical evidence and do not disclose report content.

Apply [P07](../../PENSIONS-ACCEPTANCE-164.md#p07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
