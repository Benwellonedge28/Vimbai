<!-- Src Settlements interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `deductions.rs`, `failed_settlement.rs`, `lump_sum_benefit.rs`, `periodic_benefit.rs`, `reconciliation.rs`, `recovery_plan.rs`, `refund_settlement.rs`, `returned_settlement.rs`, `settlement.rs`, `settlement_confirmation.rs`, `settlement_instruction.rs`, `settlement_request.rs`, `settlement_schedule.rs`, `settlement_status.rs`, `transfer_settlement.rs`. The pinned owner design declares `src/settlements/mod.rs` at line 1592.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate approval from observed settlement, allocation and ledger posting. Match owner proof, not labels or numerical agreement. Expose only mapped local interfaces: `deductions.rs`, `disability_benefit.rs`, `failed_settlement.rs`, `lump_sum_benefit.rs`, `overpayment.rs`, `periodic_benefit.rs`, `reconciliation.rs`, `recovery_plan.rs`, `refund_settlement.rs`, `returned_settlement.rs`, `settlement.rs`, `settlement_confirmation.rs`, `settlement_instruction.rs`, `settlement_request.rs`, `settlement_schedule.rs`, `settlement_status.rs`, `survivor_benefit.rs`, `transfer_settlement.rs`, `underpayment.rs`, `withholding_reference.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `deductions.rs`, `failed_settlement.rs`, `lump_sum_benefit.rs`, `periodic_benefit.rs`, `reconciliation.rs`, `recovery_plan.rs`, `refund_settlement.rs`, `returned_settlement.rs`, `settlement.rs`, `settlement_confirmation.rs`, `settlement_instruction.rs`, `settlement_request.rs`, `settlement_schedule.rs`, `settlement_status.rs`, `transfer_settlement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified fund or custody evidence and qualified domain facts
   ↓
Src Settlements interface composition
   ↓
Accounting recognition and Ledger Services receipt intake
~~~

# Scalability

No semantic limit is imposed on eligible settlements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmountMismatch`, `ReceiptUnverified`, `PostingOutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `settlement_id`, `recognition_ref`, `posting_receipt_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD60 approved and USD40 observed leaves USD20 open; posting a journal cannot mark the remainder settled. For this module, compare closure over `deductions.rs`, `failed_settlement.rs`, `lump_sum_benefit.rs`, `periodic_benefit.rs`, `reconciliation.rs`, `recovery_plan.rs`, `refund_settlement.rs`, `returned_settlement.rs`, `settlement.rs`, `settlement_confirmation.rs`, `settlement_instruction.rs`, `settlement_request.rs`, `settlement_schedule.rs`, `settlement_status.rs`, `transfer_settlement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
