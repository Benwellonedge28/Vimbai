<!-- Penalty Policy Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the penalty policy binding contract for Partnerships `defaults`. The pinned owner design declares `src/defaults/penalty_policy_binding.rs` at line 1717.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

An obligation, priority determination, payment proposal, confirmed payment and waiver are distinct; no residual distribution before outstanding creditors are resolved or independently reserved under approved terms. For penalty policy binding, pin the defaults record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

# Integration

~~~text
approved dissolution or settlement plan and creditor confirmation
   ↓
Penalty Policy Binding evidence boundary
   ↓
creditor reconciliation and Accounting
~~~

# Scalability

No semantic limit is imposed on eligible penalty policy binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `PriorityUnknown`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `creditor_id`, `claim_priority`, `obligation_ref`, `verified_settlement_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** USD3,000 owed, no payment evidence: keep USD3,000 outstanding and block an unrestricted residual distribution. USD2,500 confirmed alone leaves USD500; a separately authorized waiver confirms any reduction. At the penalty policy binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: For penalty policy binding, pin the defaults record, scope and business-effective interval. Compare the independent source result, not an inferred write.
