# Ownership

This file owns the working capital module surface contract for Treasury `working_capital`. The planned target `src/working_capital/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at pinned source line 502.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `cash_conversion_cycle_result.rs`, `collection_forecast.rs`, `inventory_reference.rs`, `operating_cycle_result.rs`, `optimization_proposal.rs`, `payables_reference.rs`, `payment_forecast.rs`, `receivables_reference.rs`, `working_capital_position.rs`, `working_capital_requirement.rs`. Import is inert and cannot approve or move money.

Working capital reports rely on complete scoped measures rather than borrowing unknown cash availability.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
working capital module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible working capital module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Give one complete cash source and one unresolved current-assets observation; show partial calculations with cited scope and no approved position claim.

Original acceptance context: Apply [L](../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
