# Ownership

This file owns the liquidity / buffers module surface contract for Treasury `liquidity/buffers`. The planned target `src/liquidity/buffers/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at pinned source line 397.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `buffer_utilization.rs`, `contingency_reserve.rs`, `emergency_reserve.rs`, `liquidity_buffer.rs`, `minimum_cash.rs`, `operating_reserve.rs`. Import is inert and cannot approve or move money.

Hypothetical buffer targets do not exceed qualified cash or turn restricted value into reserve availability.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
liquidity / buffers module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible liquidity / buffers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Given known USD100 and unknown bank status elsewhere, show buffer target against known amount only with incomplete requirement coverage.

Original acceptance context: Apply [L](../../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
