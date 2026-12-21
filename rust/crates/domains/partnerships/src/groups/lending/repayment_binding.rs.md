<!-- Repayment Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the repayment binding contract for Partnerships `groups/lending`. The pinned owner design declares `src/groups/lending/repayment_binding.rs` at line 1576.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Voting, schedule, pool contribution and actual payout remain separate. Only eligible, confirmed contributions affect available pool; no transfer execution by Partnerships. For repayment binding, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible.

# Integration

~~~text
approved venture or group rules and participant facts
   ↓
Repayment Binding evidence boundary
   ↓
group-cycle projection and authorized reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible repayment binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContributionUnverified`, `VoteScopeMismatch`, `PayoutUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `pool_id`, `cycle_id`, `participant_scope`, `payout_revision`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Three participants pledge USD20 each but only two contributions are verified. Pool shows USD40 confirmed and USD20 outstanding; proposed USD60 payout is blocked. At the repayment binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: For repayment binding, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible. Compare the independent source result, not an inferred write.
