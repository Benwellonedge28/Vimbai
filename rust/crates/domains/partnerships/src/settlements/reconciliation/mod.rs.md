<!-- Src Settlements Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `accounting_reconciliation.rs`, `duplicate_settlement_guard.rs`, `outstanding_settlement.rs`, `settlement_evidence.rs`, `uncertain_outcome.rs`. The pinned owner design declares `src/settlements/reconciliation/mod.rs` at line 1259.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

An obligation, priority determination, payment proposal, confirmed payment and waiver are distinct; no residual distribution before outstanding creditors are resolved or independently reserved under approved terms. Expose the mapped local interfaces: `accounting_reconciliation.rs`, `duplicate_settlement_guard.rs`, `outstanding_settlement.rs`, `settlement_evidence.rs`, `uncertain_outcome.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `accounting_reconciliation.rs`, `duplicate_settlement_guard.rs`, `outstanding_settlement.rs`, `settlement_evidence.rs`, `uncertain_outcome.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved dissolution or settlement plan and creditor confirmation
   ↓
Src Settlements Reconciliation module boundary
   ↓
creditor reconciliation and Accounting
~~~

# Scalability

No semantic limit is imposed on eligible settlements / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `PriorityUnknown`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `creditor_id`, `claim_priority`, `obligation_ref`, `verified_settlement_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD3,000 owed, no payment evidence: keep USD3,000 outstanding and block an unrestricted residual distribution. USD2,500 confirmed alone leaves USD500; a separately authorized waiver confirms any reduction. In a synthetic composition fixture, import each previously qualified child (`accounting_reconciliation.rs`, `duplicate_settlement_guard.rs`, `outstanding_settlement.rs`, `settlement_evidence.rs`, `uncertain_outcome.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
