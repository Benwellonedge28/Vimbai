<!-- Src Settlements Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `accounting_receipt_binding.rs`, `duplicate_settlement_guard.rs`, `outstanding_settlement.rs`, `settlement_allocation.rs`, `settlement_reconciliation.rs`, `treasury_evidence_binding.rs`. The pinned owner design declares `src/settlements/reconciliation/mod.rs` at line 1325.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Proposals are inert and never execute payments or create settlement. Verify settlement evidence, then allocate once against an eligible obligation; conserve applied plus unapplied under exact currency. Retained or prepaid amounts stay classified rather than netted by default. Expose declared child interfaces: `accounting_receipt_binding.rs`, `duplicate_settlement_guard.rs`, `outstanding_settlement.rs`, `settlement_allocation.rs`, `settlement_reconciliation.rs`, `treasury_evidence_binding.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `accounting_receipt_binding.rs`, `duplicate_settlement_guard.rs`, `outstanding_settlement.rs`, `settlement_allocation.rs`, `settlement_reconciliation.rs`, `treasury_evidence_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
observed settlement and qualified planning inputs
   ↓
Src Settlements Reconciliation module boundary
   ↓
approved allocation and outstanding-balance review
~~~

# Scalability

No semantic limit is imposed on eligible settlements / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `AllocationConflict`, `ReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `SettlementRef`, `AllocationId`, `Applied`, `Unapplied`, `Currency`, `RetentionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid. In a synthetic composition fixture, import each previously qualified child (`accounting_receipt_binding.rs`, `duplicate_settlement_guard.rs`, `outstanding_settlement.rs`, `settlement_allocation.rs`, `settlement_reconciliation.rs`, `treasury_evidence_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
