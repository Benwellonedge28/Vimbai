# Ownership

This file owns the cash position module surface contract for Treasury `cash_position`. The planned target `src/cash_position/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at pinned source line 370.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `available_cash.rs`, `cash_in_transit.rs`, `closing_position.rs`, `committed_cash.rs`, `consolidated_position.rs`, `currency_position.rs`, `current_position.rs`, `opening_position.rs`, `position_reconciliation.rs`, `restricted_cash.rs`, `treasury_position.rs`. Import is inert and cannot approve or move money.

Cash positions separate observed, restricted and expected values by denomination.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
cash position module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible cash position module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): For three source observations require the exact USD observed and forecast series and EUR restriction; unknown category cannot become a confirmed total.

Original acceptance context: Apply [L](../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
