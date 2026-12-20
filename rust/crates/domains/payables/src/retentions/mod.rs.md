<!-- Src Retentions composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src retentions module surface and declared child composition, including `defects_period_binding.rs`, `milestone_evidence.rs`, `partial_release.rs`, `release_conditions.rs`, `retention_agreement.rs`, `retention_amount_binding.rs`, `retention_dispute.rs`, `retention_percentage.rs`, `retention_period.rs`, `retention_reconciliation.rs`, `retention_reference.rs`, `retention_registry.rs`, `retention_release.rs`. The pinned owner design declares `src/retentions/mod.rs` at line 1524.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Proposals are inert and never execute payments or create settlement. Verify settlement evidence, then allocate once against an eligible obligation; conserve applied plus unapplied under exact currency. Retained or prepaid amounts stay classified rather than netted by default. Expose declared child interfaces: `defects_period_binding.rs`, `milestone_evidence.rs`, `partial_release.rs`, `release_conditions.rs`, `retention_agreement.rs`, `retention_amount_binding.rs`, `retention_dispute.rs`, `retention_percentage.rs`, `retention_period.rs`, `retention_reconciliation.rs`, `retention_reference.rs`, `retention_registry.rs`, `retention_release.rs`, `settlement_binding.rs`. Import is inert and cannot approve or move money. Keep the previously verified interfaces `defects_period_binding.rs`, `milestone_evidence.rs`, `partial_release.rs`, `release_conditions.rs`, `retention_agreement.rs`, `retention_amount_binding.rs`, `retention_dispute.rs`, `retention_percentage.rs`, `retention_period.rs`, `retention_reconciliation.rs`, `retention_reference.rs`, `retention_registry.rs`, `retention_release.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
observed settlement and qualified planning inputs
   ↓
Src Retentions composition boundary
   ↓
approved allocation and outstanding-balance review
~~~

# Scalability

No semantic limit is imposed on eligible retentions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `AllocationConflict`, `ReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `SettlementRef`, `AllocationId`, `Applied`, `Unapplied`, `Currency`, `RetentionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid. Exercise the composition with the verified neighboring interfaces `defects_period_binding.rs`, `milestone_evidence.rs`, `partial_release.rs`, `release_conditions.rs`, `retention_agreement.rs`, `retention_amount_binding.rs`, `retention_dispute.rs`, `retention_percentage.rs`, `retention_period.rs`, `retention_reconciliation.rs`, `retention_reference.rs`, `retention_registry.rs`, `retention_release.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
