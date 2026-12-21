# Ownership

This file owns the petty cash / controls module surface contract for Treasury `petty_cash/controls`. The planned target `src/petty_cash/controls/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 361.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 361 for `rust/crates/domains/treasury/src/petty_cash/controls/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `cash_overage.rs`, `cash_shortage.rs`, `custodian_handover.rs`, `fund_reconciliation.rs`, `physical_cash_count.rs`, `replenishment_policy.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: control descriptors expose recorded review outcomes without inferring authorization or effect; direct owner interfaces are exactly physical_cash_count.rs, fund_reconciliation.rs, cash_shortage.rs, cash_overage.rs, replenishment_policy.rs, custodian_handover.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `cash_overage.rs.md`, `cash_shortage.rs.md`, `custodian_handover.rs.md`, `fund_reconciliation.rs.md`, `physical_cash_count.rs.md`, `replenishment_policy.rs.md`.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
petty cash / controls module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible petty cash / controls module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two control-review records have equal amounts but one missing review reference; missing remains unqualified and neither causes a cash action.

Case trace: [l](../../../TREASURY-ACCEPTANCE-157.md#l).

Apply [L](../../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
