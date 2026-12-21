# Ownership

This file owns the petty cash / transactions module surface contract for Treasury `petty_cash/transactions`. The planned target `src/petty_cash/transactions/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 343.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 343 for `rust/crates/domains/treasury/src/petty_cash/transactions/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `cash_return.rs`, `petty_cash_payment.rs`, `petty_cash_receipt.rs`, `replenishment.rs`, `transaction_correction.rs`, `transaction_history.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: transaction catalogue distinguishes original recorded expense and correction reference; a proposed correction does not rewrite prior evidence; direct owner interfaces are exactly petty_cash_receipt.rs, petty_cash_payment.rs, replenishment.rs, cash_return.rs, transaction_correction.rs, transaction_history.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `cash_return.rs.md`, `petty_cash_payment.rs.md`, `petty_cash_receipt.rs.md`, `replenishment.rs.md`, `transaction_correction.rs.md`, `transaction_history.rs.md`.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
petty cash / transactions module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible petty cash / transactions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Expense E1 and draft correction C1 are both listed; E1 remains present and C1 retains draft state until independent owner evidence exists.

Case trace: [l](../../../TREASURY-ACCEPTANCE-157.md#l).

Apply [L](../../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
