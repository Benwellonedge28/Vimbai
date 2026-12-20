<!-- Authoritative Balance; planned design only, no implementation claimed. -->

# Ownership

This file owns the authoritative balance verification fixture for Banking `tests/balances`. The pinned owner design declares `tests/balances/authoritative_balance.rs` at line 3171.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Differentiate projected, booked, cleared, blocked, conditional and independently available amounts. A placeholder response or nominal facility limit is not cash the user can spend. Reconcile completeness and cutoff independent of amount. Exercise authoritative balance with inert source, scoped IDs, qualified expected values and a failing case. Compare exact original evidence; no real connector or funds movement.

# Integration

~~~text
qualified bank observations and independent availability facts
   ↓
Authoritative Balance
   ↓
cash analysis, account and Treasury review
~~~

# Scalability

No semantic limit is imposed on eligible authoritative balance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BalanceUnqualified`, `UnknownAvailability`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AccountRef`, `ObservedAt`, `SourceRef`, `BalanceKind`, `Currency`, `ExactAmount`, `Restrictions`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis. For the authoritative balance boundary, assert the named invariant without changing owner state; record missing coverage separately.
