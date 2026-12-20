<!-- Src Dissolution Liabilities composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src dissolution liabilities module surface and declared child composition, including `contingent_liabilities.rs`, `creditor_discount.rs`, `creditor_register_binding.rs`, `liability_reconciliation.rs`, `outstanding_obligations.rs`, `partner_loan_binding.rs`. The pinned owner design declares `src/dissolution/liabilities/mod.rs` at line 1306.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

An obligation, priority determination, payment proposal, confirmed payment and waiver are distinct; no residual distribution before outstanding creditors are resolved or independently reserved under approved terms. Expose the mapped local interfaces: `contingent_liabilities.rs`, `creditor_discount.rs`, `creditor_register_binding.rs`, `creditor_settlement_binding.rs`, `liability_reconciliation.rs`, `outstanding_obligations.rs`, `partner_loan_binding.rs`. Merely importing the module performs no persistence, notification or payment. Keep the previously verified interfaces `contingent_liabilities.rs`, `creditor_discount.rs`, `creditor_register_binding.rs`, `liability_reconciliation.rs`, `outstanding_obligations.rs`, `partner_loan_binding.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved dissolution or settlement plan and creditor confirmation
   ↓
Src Dissolution Liabilities composition boundary
   ↓
creditor reconciliation and Accounting
~~~

# Scalability

No semantic limit is imposed on eligible dissolution / liabilities module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `PriorityUnknown`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `creditor_id`, `claim_priority`, `obligation_ref`, `verified_settlement_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD3,000 owed, no payment evidence: keep USD3,000 outstanding and block an unrestricted residual distribution. USD2,500 confirmed alone leaves USD500; a separately authorized waiver confirms any reduction. Exercise the composition with the verified neighboring interfaces `contingent_liabilities.rs`, `creditor_discount.rs`, `creditor_register_binding.rs`, `liability_reconciliation.rs`, `outstanding_obligations.rs`, `partner_loan_binding.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
