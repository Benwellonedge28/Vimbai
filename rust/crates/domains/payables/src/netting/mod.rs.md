<!-- Src Netting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_binding.rs`, `bilateral_netting.rs`, `legal_offset_right_binding.rs`, `multilateral_netting_binding.rs`, `netting_agreement.rs`, `netting_approval.rs`, `netting_eligibility.rs`, `netting_reconciliation.rs`, `netting_request.rs`, `payable_position_binding.rs`, `receivable_position_binding.rs`, `settlement_intention_binding.rs`. The pinned owner design declares `src/netting/mod.rs` at line 1621.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Proposals are inert and never execute payments or create settlement. Verify settlement evidence, then allocate once against an eligible obligation; conserve applied plus unapplied under exact currency. Retained or prepaid amounts stay classified rather than netted by default. Expose declared child interfaces: `accounting_binding.rs`, `bilateral_netting.rs`, `legal_offset_right_binding.rs`, `multilateral_netting_binding.rs`, `netting_agreement.rs`, `netting_approval.rs`, `netting_eligibility.rs`, `netting_reconciliation.rs`, `netting_request.rs`, `payable_position_binding.rs`, `receivable_position_binding.rs`, `settlement_intention_binding.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `accounting_binding.rs`, `bilateral_netting.rs`, `legal_offset_right_binding.rs`, `multilateral_netting_binding.rs`, `netting_agreement.rs`, `netting_approval.rs`, `netting_eligibility.rs`, `netting_reconciliation.rs`, `netting_request.rs`, `payable_position_binding.rs`, `receivable_position_binding.rs`, `settlement_intention_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
observed settlement and qualified planning inputs
   ↓
Src Netting interface composition
   ↓
approved allocation and outstanding-balance review
~~~

# Scalability

No semantic limit is imposed on eligible netting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `AllocationConflict`, `ReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `SettlementRef`, `AllocationId`, `Applied`, `Unapplied`, `Currency`, `RetentionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid. For this module, compare closure over `accounting_binding.rs`, `bilateral_netting.rs`, `legal_offset_right_binding.rs`, `multilateral_netting_binding.rs`, `netting_agreement.rs`, `netting_approval.rs`, `netting_eligibility.rs`, `netting_reconciliation.rs`, `netting_request.rs`, `payable_position_binding.rs`, `receivable_position_binding.rs`, `settlement_intention_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
