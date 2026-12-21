# Ownership

This file owns the benefits / payment forms module surface contract for Pensions `benefits/payment_forms`. The planned target `src/benefits/payment_forms/mod.rs` appears in the [pinned master](../../../PENSIONS-DESIGN.md) at source line 902.

Exact planned placement: [pinned master](../../../PENSIONS-DESIGN.md) at source line 902; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

A projection or eligibility decision cannot disburse; transfer-out and destination acceptance are distinct and tied to the same scoped operation. Expose only mapped local interfaces: `annuity_reference.rs`, `deferred_income.rs`, `lump_sum.rs`, `partial_lump_sum.rs`, `periodic_income.rs`, `programmed_withdrawal.rs`. Importing the module does not advance a business state.

Reconciliation rule: Payment form is an inert descriptor type and edition, not an applied payment instruction, settlement observation or destination acceptance. Composition preserves references without implying an amount is payable or paid. Exact direct child contracts: `annuity_reference.rs`, `deferred_income.rs`, `lump_sum.rs`, `partial_lump_sum.rs`, `periodic_income.rs`, `programmed_withdrawal.rs`. Direct child contracts: `annuity_reference.rs`, `deferred_income.rs`, `lump_sum.rs`, `partial_lump_sum.rs`, `periodic_income.rs`, `programmed_withdrawal.rs`.

# Integration

```text
approved rule edition and member evidence
   ↓
benefits / payment forms module surface
   ↓
benefit review and authorized settlement observer
```

Preserve original scoped source and exact evidence; planned, eligible, approved, observed settlement and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible benefits / payment forms module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EntitlementUnqualified`, `TransferUnconfirmed`, `DecisionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `entitlement_revision`, `decision_ref`, `member_ref`, `benefit_form`, `transfer_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Supply two synthetic form descriptors F1 and F2 with the same display label and different stable form IDs, one with an observed destination-reference metadata value and one absent. Preserve distinct descriptors and evidence grades; no disbursement or financial instruction is emitted.

Apply [P03](../../../PENSIONS-ACCEPTANCE-164.md#p03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
