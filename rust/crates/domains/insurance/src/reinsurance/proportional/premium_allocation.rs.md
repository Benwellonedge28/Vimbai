<!-- Premium Allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns the premium allocation contract for Insurance `reinsurance/proportional`. The pinned owner design declares `src/reinsurance/proportional/premium_allocation.rs` at line 789.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Allocate only to participating scopes under effective terms; assess gross claim separately from any recovery. For premium allocation, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once.

# Integration

~~~text
participant scope and signed allocation terms
   ↓
Premium Allocation
   ↓
coverage and recoverables views
~~~

# Scalability

No semantic limit is imposed on eligible premium allocation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ParticipationUnproven`, `TreatyNotEffective`, `AllocationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `participation_ref`, `treaty_edition`, `counterparty_ref`, `applied_share`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve a USD100 gross claim with 30% ceded. Keep gross USD100; assessed recoverable USD30 does not become cash before a matched receipt. For the premium allocation boundary, assert the named invariant without changing owner state; record missing coverage separately.
