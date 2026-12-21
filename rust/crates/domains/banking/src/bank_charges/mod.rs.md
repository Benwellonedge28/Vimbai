# Ownership

This file owns the bank charges module surface contract for Banking `bank_charges`. The planned target `src/bank_charges/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 1822.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Differentiate projected, booked, cleared, blocked, conditional and independently available amounts. A placeholder response or nominal facility limit is not cash the user can spend. Reconcile completeness and cutoff independent of amount. Expose declared child interfaces: `bank_charge.rs`, `banking_interest_reference.rs`, `charge_classification.rs`, `charge_comparison.rs`, `charge_dispute_reference.rs`, `charge_reconciliation.rs`, `charge_schedule_reference.rs`, `expected_charge.rs`, `expected_interest_reference.rs`, `interest_difference.rs`, `interest_history.rs`, `interest_rate_reference.rs`, `interest_reconciliation.rs`, `interest_terms_reference.rs`, `observed_charge.rs`, `observed_interest.rs`, `unexpected_charge.rs`. Import is inert and cannot approve or move money.

# Integration

```text
qualified bank observations and independent availability facts
   ↓
bank charges module surface
   ↓
cash analysis, account and Treasury review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible bank charges module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BalanceUnqualified`, `UnknownAvailability`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AccountRef`, `ObservedAt`, `SourceRef`, `BalanceKind`, `Currency`, `ExactAmount`, `Restrictions`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C](../../BANKING-ACCEPTANCE-157.md#c) (related regression evidence; primary module case: [E](../../BANKING-ACCEPTANCE-157.md#e)) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L1822) declares this planned module, not an active implementation. Extend [E](../../BANKING-ACCEPTANCE-157.md#e) using isolated synthetic fixtures only.

An observed USD5 fee pending owner receipt remains unposted; observed balance and available cash do not change from fee report alone.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
