# Ownership

This file owns the foreign exchange module surface contract for Banking `foreign_exchange`. The planned target `src/foreign_exchange/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2105.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Read and record only evidence; initiation, custody, execution and legally binding orders are out of scope. Distinguish authorization, instruction, clearing, booked, reversal and externally verified settlement. FX needs qualified direction and source; initial amount cannot prove conversion. Expose declared child interfaces: `bank_exchange_observation.rs`, `conversion_receipt_reference.rs`, `destination_amount.rs`, `destination_currency_reference.rs`, `exchange_fee_observation.rs`, `exchange_observation_history.rs`, `exchange_spread_reference.rs`, `executed_rate_observation.rs`, `foreign_exchange_reconciliation.rs`, `quoted_rate_reference.rs`, `source_amount.rs`, `source_currency_reference.rs`. Import is inert and cannot approve or move money.

# Integration

```text
authorized observations from bank/payment sources
   ↓
foreign exchange module surface
   ↓
settlement evidence and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible foreign exchange module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `QuoteMissing`, `SourceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `SourceRef`, `InstrumentId`, `OperationId`, `Amount`, `Currency`, `Direction`, `ValueDate`, `SettlementRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [F](../../BANKING-ACCEPTANCE-157.md#f) (related regression evidence; primary module case: [C](../../BANKING-ACCEPTANCE-157.md#c)) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L2105) declares this planned module, not an active implementation. Extend [C](../../BANKING-ACCEPTANCE-157.md#c) using isolated synthetic fixtures only.

USD100 observed and an unrelated currency restriction with no approved FX basis cannot yield normalized available funds or settlement.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
