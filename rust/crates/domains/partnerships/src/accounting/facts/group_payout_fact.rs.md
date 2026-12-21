<!-- Group Payout Fact evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the group payout fact contract for Partnerships `accounting/facts`. The pinned owner design declares `src/accounting/facts/group_payout_fact.rs` at line 1755.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Allocation uses closed period scope, approved ratios and explicit residual beneficiary or review policy. Do not overwrite a read source or infer statutory treatment. For group payout fact, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible.

# Integration

~~~text
approved prior-period figures and ratio edition
   ↓
Group Payout Fact evidence boundary
   ↓
Accounting recognition and partner statements
~~~

# Scalability

No semantic limit is imposed on eligible group payout fact work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisNotApproved`, `AllocationOutOfBalance`, `JurisdictionUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `period_ref`, `allocation_edition`, `input_receipt_refs`, `residual_rule`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Allocate USD100.01 at equal approved ratios using recorded cent-residual rule: totals equal USD100.01; changing the partner sort order cannot change recipient of the cent. At the group payout fact boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: For group payout fact, match original intent, counterparty scope, purpose, currency and exact amount; allow only independent receipt evidence to confirm application, and keep any remainder visible. Compare the independent source result, not an inferred write.
