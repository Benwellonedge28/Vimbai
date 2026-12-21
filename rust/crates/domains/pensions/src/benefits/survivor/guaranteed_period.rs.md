# Ownership

This file owns the guaranteed period contract for Pensions `benefits/survivor`. The planned target `src/benefits/survivor/guaranteed_period.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 891.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

A projection or eligibility decision cannot disburse; transfer-out and destination acceptance are distinct and tied to the same scoped operation. For guaranteed period, pin the benefits / survivor record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

Use the issuing owner's explicit guaranteed period dates, not a presumed duration after an event.

# Integration

```text
approved rule edition and member evidence
   ↓
guaranteed period
   ↓
benefit review and authorized settlement observer
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible guaranteed period work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EntitlementUnqualified`, `TransferUnconfirmed`, `DecisionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `entitlement_revision`, `decision_ref`, `member_ref`, `benefit_form`, `transfer_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An approved period January to June includes June, excludes July, and does not itself establish any payment.

Apply [P03](../../../PENSIONS-ACCEPTANCE-164.md#p03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
