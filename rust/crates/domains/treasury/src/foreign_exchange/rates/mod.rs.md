# Ownership

This file owns the foreign exchange / rates module surface contract for Treasury `foreign_exchange/rates`. The planned target `src/foreign_exchange/rates/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 588.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 588 for `rust/crates/domains/treasury/src/foreign_exchange/rates/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Use approved source, quote direction, exact value and cutoff; missing rate does not equal 1. Keep exposure and hypothetical or independently evidenced hedge separate. No trade, order submission or settlement instructions. Expose declared child interfaces: `cross_rate_reference.rs`, `forward_rate_reference.rs`, `rate_selection_policy.rs`, `spot_rate_reference.rs`, `stale_rate_handling.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: rate catalogue retains exact source pair, direction and edition; missing observation stays unavailable; direct owner interfaces are exactly spot_rate_reference.rs, forward_rate_reference.rs, cross_rate_reference.rs, rate_selection_policy.rs, stale_rate_handling.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `cross_rate_reference.rs.md`, `forward_rate_reference.rs.md`, `rate_selection_policy.rs.md`, `spot_rate_reference.rs.md`, `stale_rate_handling.rs.md`.

# Integration

```text
qualified FX source and scoped exposure facts
   ↓
foreign exchange / rates module surface
   ↓
converted analytical view and hedging review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible foreign exchange / rates module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuoteUnavailable`, `QuoteDirectionMismatch`, `ExposureUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `QuoteRef`, `QuoteDirection`, `CurrencyPair`, `QuoteEdition`, `AsOf`, `SourceAmount`, `ConvertedView`, `ExposureRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Only an A-to-B observation exists for edition R1; lookup for B-to-A or R2 returns unresolved, not a fabricated quote.

Case trace: [n](../../../TREASURY-ACCEPTANCE-157.md#n).

Apply [N](../../../TREASURY-ACCEPTANCE-157.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
