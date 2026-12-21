<!-- Src Restructuring interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `debt_exchange_binding.rs`, `derecognition_assessment_binding.rs`, `instalment_restructuring.rs`, `interest_modification.rs`, `maturity_extension.rs`, `modification_measurement_binding.rs`, `original_obligation_binding.rs`, `principal_concession.rs`, `replacement_obligation.rs`, `restructuring_agreement.rs`, `restructuring_approval.rs`, `restructuring_context.rs`, `restructuring_reconciliation.rs`, `restructuring_request.rs`, `settlement_concession.rs`. The pinned owner design declares `src/restructuring/mod.rs` at line 1455.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep estimated loss, allowance, approved write-off, extinguishment and recovered cash separately. Use qualified calculation owners and preserve independent authority for assignment. No legal, payment, credit or contract enforcement actions. Expose declared child interfaces: `debt_exchange_binding.rs`, `derecognition_assessment_binding.rs`, `instalment_restructuring.rs`, `interest_modification.rs`, `maturity_extension.rs`, `modification_measurement_binding.rs`, `original_obligation_binding.rs`, `principal_concession.rs`, `replacement_obligation.rs`, `restructuring_agreement.rs`, `restructuring_approval.rs`, `restructuring_context.rs`, `restructuring_reconciliation.rs`, `restructuring_request.rs`, `settlement_concession.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `debt_exchange_binding.rs`, `derecognition_assessment_binding.rs`, `instalment_restructuring.rs`, `interest_modification.rs`, `maturity_extension.rs`, `modification_measurement_binding.rs`, `original_obligation_binding.rs`, `principal_concession.rs`, `replacement_obligation.rs`, `restructuring_agreement.rs`, `restructuring_approval.rs`, `restructuring_context.rs`, `restructuring_reconciliation.rs`, `restructuring_request.rs`, `settlement_concession.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified exposure evidence and approved accounting policies
   ↓
Src Restructuring interface composition
   ↓
approved impairment, assignment and recovery review
~~~

# Scalability

No semantic limit is imposed on eligible restructuring module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnqualified`, `RecoveryUnverified`, `WriteOffUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ExposureId`, `MethodEdition`, `SourceRef`, `OwnerApproval`, `Allowance`, `WriteOffRef`, `RecoveryReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 gross and USD 20 allowance are not a USD 20 receipt or write-off. A subsequent verified recovery must attach to its original written-off item and count only once. For this module, compare closure over `debt_exchange_binding.rs`, `derecognition_assessment_binding.rs`, `instalment_restructuring.rs`, `interest_modification.rs`, `maturity_extension.rs`, `modification_measurement_binding.rs`, `original_obligation_binding.rs`, `principal_concession.rs`, `replacement_obligation.rs`, `restructuring_agreement.rs`, `restructuring_approval.rs`, `restructuring_context.rs`, `restructuring_reconciliation.rs`, `restructuring_request.rs`, `settlement_concession.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
