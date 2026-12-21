# Ownership

This file owns the petty cash / funds module surface contract for Treasury `petty_cash/funds`. The planned target `src/petty_cash/funds/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 332.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 332 for `rust/crates/domains/treasury/src/petty_cash/funds/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `fund_closure.rs`, `fund_creation.rs`, `fund_custodian.rs`, `fund_limit.rs`, `fund_register.rs`, `imprest_fund.rs`, `petty_cash_fund.rs`, `revolving_fund.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: fund registry keeps individual fund IDs, currency, and restrictions distinct from custody or money movement; direct owner interfaces are exactly petty_cash_fund.rs, fund_register.rs, fund_creation.rs, imprest_fund.rs, revolving_fund.rs, fund_limit.rs, fund_custodian.rs, fund_closure.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `fund_closure.rs.md`, `fund_creation.rs.md`, `fund_custodian.rs.md`, `fund_limit.rs.md`, `fund_register.rs.md`, `imprest_fund.rs.md`, `petty_cash_fund.rs.md`, `revolving_fund.rs.md`.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
petty cash / funds module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible petty cash / funds module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fund F1 and F2 share a display label but F1 is restricted; listing shows independent restriction statuses and no inferred availability.

Case trace: [l](../../../TREASURY-ACCEPTANCE-157.md#l).

Apply [L](../../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
