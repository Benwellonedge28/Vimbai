# Ownership

This file owns the spouse benefit contract for Pensions `benefits/survivor`. The planned target `src/benefits/survivor/spouse_benefit.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 887.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

A projection or eligibility decision cannot disburse; transfer-out and destination acceptance are distinct and tied to the same scoped operation. For spouse benefit, pin the benefits / survivor record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Record the supplied scheme's award reference separately from recorded relationship facts.

# Integration

```text
approved rule edition and member evidence
   ↓
spouse benefit
   ↓
benefit review and authorized settlement observer
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible spouse benefit work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EntitlementUnqualified`, `TransferUnconfirmed`, `DecisionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `entitlement_revision`, `decision_ref`, `member_ref`, `benefit_form`, `transfer_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A relationship reference and a draft benefit remain linked but no effective award is created until the owner's approval arrives.

Apply [P03](../../../PENSIONS-ACCEPTANCE-164.md#p03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
