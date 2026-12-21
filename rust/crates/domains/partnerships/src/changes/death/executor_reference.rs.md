<!-- Executor Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the executor reference contract for Partnerships `changes/death`. The pinned owner design declares `src/changes/death/executor_reference.rs` at line 967.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. For executor reference, pin the changes / death record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

# Integration

~~~text
approved partner event and valuation references
   ↓
Executor Reference evidence boundary
   ↓
partner registry, Accounting and successor review
~~~

# Scalability

No semantic limit is imposed on eligible executor reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InterestRevisionConflict`, `ValuationUnqualified`, `SuccessionAuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A valuation supports new terms on July 1 but the proposed transfer lacks approval; the June and July effective partner ledgers retain prior ownership and the proposal remains pending. At the executor reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: For executor reference, pin the changes / death record, scope and business-effective interval. Compare the independent source result, not an inferred write.
