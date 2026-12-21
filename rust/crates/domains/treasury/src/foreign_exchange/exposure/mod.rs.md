# Ownership

This file owns the foreign exchange / exposure module surface contract for Treasury `foreign_exchange/exposure`. The planned target `src/foreign_exchange/exposure/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 604.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 604 for `rust/crates/domains/treasury/src/foreign_exchange/exposure/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Use approved source, quote direction, exact value and cutoff; missing rate does not equal 1. Keep exposure and hypothetical or independently evidenced hedge separate. No trade, order submission or settlement instructions. Expose declared child interfaces: `currency_exposure.rs`, `economic_exposure.rs`, `exposure_reconciliation.rs`, `forecast_exposure.rs`, `gross_exposure.rs`, `net_exposure.rs`, `transaction_exposure.rs`, `translation_exposure_inputs.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: exposure records retain denomination and observation window independently from valuation results; direct owner interfaces are exactly currency_exposure.rs, transaction_exposure.rs, translation_exposure_inputs.rs, economic_exposure.rs, gross_exposure.rs, net_exposure.rs, forecast_exposure.rs, exposure_reconciliation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `currency_exposure.rs.md`, `economic_exposure.rs.md`, `exposure_reconciliation.rs.md`, `forecast_exposure.rs.md`, `gross_exposure.rs.md`, `net_exposure.rs.md`, `transaction_exposure.rs.md`, `translation_exposure_inputs.rs.md`.

# Integration

```text
qualified FX source and scoped exposure facts
   ↓
foreign exchange / exposure module surface
   ↓
converted analytical view and hedging review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible foreign exchange / exposure module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuoteUnavailable`, `QuoteDirectionMismatch`, `ExposureUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `QuoteRef`, `QuoteDirection`, `CurrencyPair`, `QuoteEdition`, `AsOf`, `SourceAmount`, `ConvertedView`, `ExposureRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic exposures E1 and E2 have equal face values in different currencies and distinct dates; reader returns two typed rows without summing or converting.

Case trace: [n](../../../TREASURY-ACCEPTANCE-157.md#n).

Apply [N](../../../TREASURY-ACCEPTANCE-157.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
