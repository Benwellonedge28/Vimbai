# Ownership

This file owns the cash management / movements module surface contract for Treasury `cash_management/movements`. The planned target `src/cash_management/movements/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 306.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 306 for `rust/crates/domains/treasury/src/cash_management/movements/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `cash_deposit.rs`, `cash_inflow.rs`, `cash_movement.rs`, `cash_outflow.rs`, `cash_withdrawal.rs`, `movement_classification.rs`, `movement_confirmation.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: movement descriptor distinguishes reported deposit/withdrawal from qualified confirmation and does not treat directions as movement requests; direct owner interfaces are exactly cash_movement.rs, cash_inflow.rs, cash_outflow.rs, cash_deposit.rs, cash_withdrawal.rs, movement_classification.rs, movement_confirmation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `cash_deposit.rs.md`, `cash_inflow.rs.md`, `cash_movement.rs.md`, `cash_outflow.rs.md`, `cash_withdrawal.rs.md`, `movement_classification.rs.md`, `movement_confirmation.rs.md`.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
cash management / movements module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible cash management / movements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture deposit D=10 and withdrawal W=10 have distinct source IDs; only D has an external receipt record, so W remains unconfirmed despite equal magnitude.

Case trace: [l](../../../TREASURY-ACCEPTANCE-157.md#l).

Apply [L](../../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
