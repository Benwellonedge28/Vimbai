# Ownership

This file owns the adjustments / categories module surface contract for Banking `adjustments/categories`. The planned target `src/adjustments/categories/mod.rs` appears in the [pinned master](../../../BANKING-DESIGN.md) at source line 1584.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

A bank adjustment is an evidenced proposal. Accounting owns posting intent and Ledger Services owns durable receipts. Corrections append to history and refer to originals; an accepted local adjustment does not prove posting or settlement. Expose declared child interfaces: `bank_charge_adjustment.rs`, `bank_error_adjustment.rs`, `book_error_adjustment.rs`, `direct_credit_adjustment.rs`, `direct_debit_adjustment.rs`, `foreign_exchange_adjustment.rs`, `interest_adjustment.rs`, `rounding_adjustment.rs`. Import is inert and cannot approve or move money.

# Integration

```text
qualified external observation and approved correction/reversal basis
   ↓
adjustments / categories module surface
   ↓
Accounting recognition and Ledger Services reconciliation
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible adjustments / categories module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `PostingUnknown`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AdjustmentId`, `OriginalEntryRef`, `SourceOwner`, `Scope`, `Currency`, `ExactDelta`, `ApprovalRef`, `PostingReceipt`, `ResultStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [E](../../../BANKING-ACCEPTANCE-157.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L1584) declares this planned module, not an active implementation. Extend [E](../../../BANKING-ACCEPTANCE-157.md#e) using isolated synthetic fixtures only.

Independently supported USD5 fee is a fee observation only. Equal-value adjustment with another evidence type cannot reuse category or qualify posting.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
