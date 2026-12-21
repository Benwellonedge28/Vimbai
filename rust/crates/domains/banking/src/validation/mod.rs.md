# Ownership

This file owns the validation module surface contract for Banking `validation`. The planned target `src/validation/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2746.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Preserve original legacy states and IDs. No fake balances, unconfirmed completion, or inferred fraud may be promoted from a label. A signal remains non-executing; ambiguous migration is stopped. Expose declared child interfaces: `account_mapping_validation.rs`, `account_validation.rs`, `adjustment_validation.rs`, `amount_validation.rs`, `balance_validation.rs`, `connection_validation.rs`, `consent_validation.rs`, `currency_validation.rs`, `evidence_validation.rs`, `identifier_validation.rs`, `institution_validation.rs`, `match_validation.rs`, `reconciliation_validation.rs`, `statement_validation.rs`, `transaction_validation.rs`, `validation_report.rs`. Import is inert and cannot approve or move money.

The facade validates historical identity mapping in addition to amount and retains explicit validation failure.

# Integration

```text
verified scoped historical records or derived signals
   ↓
validation module surface
   ↓
qualification and operator review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `SignalUnverified`, `MappingAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `LegacyEdition`, `Scope`, `MappingEdition`, `Snapshot`, `Coverage`, `ObservedStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Legacy feed total USD30 matched to the wrong account returns a mapping failure, even though totals agree.

Apply [J](../../BANKING-ACCEPTANCE-157.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
