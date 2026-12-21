# Ownership

This file owns the treasury integration module surface contract for Banking `treasury_integration`. The planned target `src/treasury_integration/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2309.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Differentiate projected, booked, cleared, blocked, conditional and independently available amounts. A placeholder response or nominal facility limit is not cash the user can spend. Reconcile completeness and cutoff independent of amount. Expose declared child interfaces: `available_cash_reference.rs`, `bank_position_reference.rs`, `banking_exposure_reference.rs`, `cash_pool_reference.rs`, `credit_facility_reference.rs`, `deposit_maturity_reference.rs`, `restricted_cash_reference.rs`, `treasury_data_snapshot.rs`, `treasury_evidence.rs`. Import is inert and cannot approve or move money.

# Integration

```text
qualified bank observations and independent availability facts
   ↓
treasury integration module surface
   ↓
cash analysis, account and Treasury review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible treasury integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BalanceUnqualified`, `UnknownAvailability`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AccountRef`, `ObservedAt`, `SourceRef`, `BalanceKind`, `Currency`, `ExactAmount`, `Restrictions`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C](../../BANKING-ACCEPTANCE-157.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L2309) declares this planned module, not an active implementation. Extend [C](../../BANKING-ACCEPTANCE-157.md#c) using isolated synthetic fixtures only.

Hand off observed USD100 and USD20 restriction as two facts plus missing qualified availability. Do not show USD80 spendable or move funds.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
