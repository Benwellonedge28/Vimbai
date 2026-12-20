<!-- Src Entitlements Calculation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `calculation_evidence.rs`, `career_average.rs`, `contribution_based.rs`, `formula_definition.rs`, `formula_inputs.rs`, `guaranteed_minimum.rs`, `points_based.rs`, `rule_evaluation.rs`, `service_based.rs`. The pinned owner design declares `src/entitlements/calculation/mod.rs` at line 835.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A projection or eligibility decision cannot disburse; transfer-out and destination acceptance are distinct and tied to the same scoped operation. Expose only mapped local interfaces: `calculation_evidence.rs`, `career_average.rs`, `contribution_based.rs`, `formula_definition.rs`, `formula_inputs.rs`, `guaranteed_minimum.rs`, `points_based.rs`, `rule_evaluation.rs`, `salary_based.rs`, `service_based.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `calculation_evidence.rs`, `career_average.rs`, `contribution_based.rs`, `formula_definition.rs`, `formula_inputs.rs`, `guaranteed_minimum.rs`, `points_based.rs`, `rule_evaluation.rs`, `service_based.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved rule edition and member evidence
   ↓
Src Entitlements Calculation interface composition
   ↓
benefit review and authorized settlement observer
~~~

# Scalability

No semantic limit is imposed on eligible entitlements / calculation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EntitlementUnqualified`, `TransferUnconfirmed`, `DecisionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `entitlement_revision`, `decision_ref`, `member_ref`, `benefit_form`, `transfer_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A transfer of USD500 is approved and the receiving scheme acknowledges a request only; neither final acceptance nor settlement may be recorded. For this module, compare closure over `calculation_evidence.rs`, `career_average.rs`, `contribution_based.rs`, `formula_definition.rs`, `formula_inputs.rs`, `guaranteed_minimum.rs`, `points_based.rs`, `rule_evaluation.rs`, `service_based.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
