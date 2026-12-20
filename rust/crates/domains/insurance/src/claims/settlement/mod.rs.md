<!-- Src Claims Settlement interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `final_settlement.rs`, `partial_settlement.rs`, `payment_reference.rs`, `settlement_acceptance.rs`, `settlement_calculation.rs`, `settlement_confirmation.rs`, `settlement_instruction.rs`, `settlement_obligation_reference.rs`, `settlement_offer.rs`, `settlement_reconciliation.rs`. The pinned owner design declares `src/claims/settlement/mod.rs` at line 521.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Record assessment, adjudication, appeal, approved obligation and observed settlement as distinct, append-only facts. Expose only mapped local interfaces: `final_settlement.rs`, `interim_payment.rs`, `partial_settlement.rs`, `payment_reference.rs`, `settlement_acceptance.rs`, `settlement_calculation.rs`, `settlement_confirmation.rs`, `settlement_instruction.rs`, `settlement_obligation_reference.rs`, `settlement_offer.rs`, `settlement_reconciliation.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `final_settlement.rs`, `partial_settlement.rs`, `payment_reference.rs`, `settlement_acceptance.rs`, `settlement_calculation.rs`, `settlement_confirmation.rs`, `settlement_instruction.rs`, `settlement_obligation_reference.rs`, `settlement_offer.rs`, `settlement_reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped incident report and policy evidence
   ↓
Src Claims Settlement interface composition
   ↓
claims decision review and independently owned settlement intake
~~~

# Scalability

No semantic limit is imposed on eligible claims / settlement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionSuperseded`, `SettlementUnverified`, `AmbiguousRecovery`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `incident_id`, `decision_revision`, `prior_decision_ref`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve USD80 after adjudicating USD100; USD0 is verified received until evidence arrives. A later partial USD30 receipt leaves USD50 unsettled; replaying it leaves USD50. For this module, compare closure over `final_settlement.rs`, `partial_settlement.rs`, `payment_reference.rs`, `settlement_acceptance.rs`, `settlement_calculation.rs`, `settlement_confirmation.rs`, `settlement_instruction.rs`, `settlement_obligation_reference.rs`, `settlement_offer.rs`, `settlement_reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
