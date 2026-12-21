<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duplicate_operation_detection.rs`, `interrupted_agreement_change.rs`, `interrupted_appropriation.rs`, `interrupted_contribution.rs`, `interrupted_dissolution.rs`, `interrupted_group_cycle.rs`, `interrupted_partner_admission.rs`, `interrupted_retirement.rs`, `interrupted_revaluation.rs`, `interrupted_settlement.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 2172.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep original identity and evidence across interruptions; restored state is read-only until fresh authority and crosswalk verification succeed. Expose the mapped local interfaces: `duplicate_operation_detection.rs`, `interrupted_agreement_change.rs`, `interrupted_appropriation.rs`, `interrupted_contribution.rs`, `interrupted_dissolution.rs`, `interrupted_group_cycle.rs`, `interrupted_group_payout.rs`, `interrupted_partner_admission.rs`, `interrupted_retirement.rs`, `interrupted_revaluation.rs`, `interrupted_settlement.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `duplicate_operation_detection.rs`, `interrupted_agreement_change.rs`, `interrupted_appropriation.rs`, `interrupted_contribution.rs`, `interrupted_dissolution.rs`, `interrupted_group_cycle.rs`, `interrupted_partner_admission.rs`, `interrupted_retirement.rs`, `interrupted_revaluation.rs`, `interrupted_settlement.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned legacy records and original operation evidence
   ↓
Src Recovery interface composition
   ↓
storage adapter, recovery and migration review
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_revision`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals. For this module, compare closure over `duplicate_operation_detection.rs`, `interrupted_agreement_change.rs`, `interrupted_appropriation.rs`, `interrupted_contribution.rs`, `interrupted_dissolution.rs`, `interrupted_group_cycle.rs`, `interrupted_partner_admission.rs`, `interrupted_retirement.rs`, `interrupted_revaluation.rs`, `interrupted_settlement.rs`, `reconciliation_plan.rs`, `recovery_context.rs`, `recovery_evidence.rs`, `recovery_verification.rs`, `uncertain_accounting_outcome.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
