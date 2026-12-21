# Ownership

This file owns the placeholder rejection verification fixture for Banking `tests/balances`. The planned target `tests/balances/placeholder_rejection.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at pinned source line 3174.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Differentiate projected, booked, cleared, blocked, conditional and independently available amounts. A placeholder response or nominal facility limit is not cash the user can spend. Reconcile completeness and cutoff independent of amount. Verify that placeholder or missing source balances are unavailable for cash decisions, even where the wire representation contains zero or no amount.

A placeholder zero is not an observed balance and restrictions do not automatically quantify spendable cash.

# Integration

```text
qualified bank observations and independent availability facts
   ↓
placeholder rejection
   ↓
cash analysis, account and Treasury review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible placeholder rejection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BalanceUnqualified`, `UnknownAvailability`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AccountRef`, `ObservedAt`, `SourceRef`, `BalanceKind`, `Currency`, `ExactAmount`, `Restrictions`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Provide placeholder zero, observed 100 and restricted 20 but no availability basis. Return separate states and unknown spendable, never 0 or 80.

Shared acceptance context: Apply [C](../../BANKING-ACCEPTANCE-157.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
