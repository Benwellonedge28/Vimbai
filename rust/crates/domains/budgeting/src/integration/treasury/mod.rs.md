<!-- Src Integration Treasury interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cash_forecast_reference.rs`, `debt_service_reference.rs`, `financing_plan_reference.rs`, `funding_availability_reference.rs`, `liquidity_position_reference.rs`, `treasury_evidence.rs`. The pinned owner design declares `src/integration/treasury/mod.rs` at line 2260.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. No money movement from a cash plan. Reserve capacity and available cash differ. Expose declared child interfaces: `cash_forecast_reference.rs`, `debt_service_reference.rs`, `financing_plan_reference.rs`, `funding_availability_reference.rs`, `liquidity_position_reference.rs`, `treasury_evidence.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `cash_forecast_reference.rs`, `debt_service_reference.rs`, `financing_plan_reference.rs`, `funding_availability_reference.rs`, `liquidity_position_reference.rs`, `treasury_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved scope, policy and source results
   ↓
Src Integration Treasury interface composition
   ↓
qualified cash estimates, restrictions and settlement refs
~~~

# Scalability

No semantic limit is imposed on eligible integration / treasury module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. For this module, compare closure over `cash_forecast_reference.rs`, `debt_service_reference.rs`, `financing_plan_reference.rs`, `funding_availability_reference.rs`, `liquidity_position_reference.rs`, `treasury_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
