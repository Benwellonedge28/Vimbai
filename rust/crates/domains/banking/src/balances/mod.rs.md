<!-- Src Balances interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `balance_currency.rs`, `balance_freshness.rs`, `balance_history.rs`, `balance_observation.rs`, `balance_snapshot.rs`, `balance_source.rs`, `balance_timestamp.rs`, `balance_type.rs`, `balance_validation.rs`. The pinned owner design declares `src/balances/mod.rs` at line 756.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Differentiate projected, booked, cleared, blocked, conditional and independently available amounts. A placeholder response or nominal facility limit is not cash the user can spend. Reconcile completeness and cutoff independent of amount. Expose declared child interfaces: `balance_currency.rs`, `balance_freshness.rs`, `balance_history.rs`, `balance_observation.rs`, `balance_snapshot.rs`, `balance_source.rs`, `balance_timestamp.rs`, `balance_type.rs`, `balance_validation.rs`, `categories/`, `comparison/`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `balance_currency.rs`, `balance_freshness.rs`, `balance_history.rs`, `balance_observation.rs`, `balance_snapshot.rs`, `balance_source.rs`, `balance_timestamp.rs`, `balance_type.rs`, `balance_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified bank observations and independent availability facts
   ↓
Src Balances interface composition
   ↓
cash analysis, account and Treasury review
~~~

# Scalability

No semantic limit is imposed on eligible balances module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BalanceUnqualified`, `UnknownAvailability`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AccountRef`, `ObservedAt`, `SourceRef`, `BalanceKind`, `Currency`, `ExactAmount`, `Restrictions`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis. For this module, compare closure over `balance_currency.rs`, `balance_freshness.rs`, `balance_history.rs`, `balance_observation.rs`, `balance_snapshot.rs`, `balance_source.rs`, `balance_timestamp.rs`, `balance_type.rs`, `balance_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
