<!-- Src Disputes interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `affected_agreement.rs`, `affected_partners.rs`, `arbitration_binding.rs`, `dispute_closure.rs`, `dispute_evidence.rs`, `dispute_reference.rs`, `dispute_type.rs`, `disputed_entitlement.rs`, `legal_proceeding_binding.rs`, `mediation_binding.rs`, `negotiation_record.rs`, `resolution_agreement.rs`, `settlement_binding.rs`. The pinned owner design declares `src/disputes/mod.rs` at line 1689.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

An obligation, priority determination, payment proposal, confirmed payment and waiver are distinct; no residual distribution before outstanding creditors are resolved or independently reserved under approved terms. Expose the mapped local interfaces: `affected_agreement.rs`, `affected_partners.rs`, `arbitration_binding.rs`, `dispute_closure.rs`, `dispute_evidence.rs`, `dispute_reference.rs`, `dispute_type.rs`, `disputed_entitlement.rs`, `legal_proceeding_binding.rs`, `mediation_binding.rs`, `negotiation_record.rs`, `resolution_agreement.rs`, `settlement_binding.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `affected_agreement.rs`, `affected_partners.rs`, `arbitration_binding.rs`, `dispute_closure.rs`, `dispute_evidence.rs`, `dispute_reference.rs`, `dispute_type.rs`, `disputed_entitlement.rs`, `legal_proceeding_binding.rs`, `mediation_binding.rs`, `negotiation_record.rs`, `resolution_agreement.rs`, `settlement_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved dissolution or settlement plan and creditor confirmation
   ↓
Src Disputes interface composition
   ↓
creditor reconciliation and Accounting
~~~

# Scalability

No semantic limit is imposed on eligible disputes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `PriorityUnknown`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `creditor_id`, `claim_priority`, `obligation_ref`, `verified_settlement_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD3,000 owed, no payment evidence: keep USD3,000 outstanding and block an unrestricted residual distribution. USD2,500 confirmed alone leaves USD500; a separately authorized waiver confirms any reduction. For this module, compare closure over `affected_agreement.rs`, `affected_partners.rs`, `arbitration_binding.rs`, `dispute_closure.rs`, `dispute_evidence.rs`, `dispute_reference.rs`, `dispute_type.rs`, `disputed_entitlement.rs`, `legal_proceeding_binding.rs`, `mediation_binding.rs`, `negotiation_record.rs`, `resolution_agreement.rs`, `settlement_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
