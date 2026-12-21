# Ownership

This file owns the hedging module surface contract for Treasury `hedging`. The planned target `src/hedging/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 615.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Use approved source, quote direction, exact value and cutoff; missing rate does not equal 1. Keep exposure and hypothetical or independently evidenced hedge separate. No trade, order submission or settlement instructions. Expose declared child interfaces: `commodity_hedge.rs`, `currency_hedge.rs`, `hedge_cost_inputs.rs`, `hedge_effectiveness_result.rs`, `hedge_instrument_reference.rs`, `hedge_monitoring.rs`, `hedge_objective.rs`, `hedge_proposal.rs`, `hedge_ratio_inputs.rs`, `hedge_relationship_reference.rs`, `hedge_strategy.rs`, `hedge_termination_reference.rs`, `interest_rate_hedge.rs`, `natural_hedge.rs`, `residual_exposure.rs`. Import is inert and cannot approve or move money.

Facade carries hedge_relationship_reference and residual_exposure separately from hedge_proposal and effectiveness observations; no proposal proves execution.

# Integration

```text
qualified FX source and scoped exposure facts
   ↓
hedging module surface
   ↓
converted analytical view and hedging review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible hedging module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuoteUnavailable`, `QuoteDirectionMismatch`, `ExposureUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `QuoteRef`, `QuoteDirection`, `CurrencyPair`, `QuoteEdition`, `AsOf`, `SourceAmount`, `ConvertedView`, `ExposureRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A forecast EUR100 exposure with an unexecuted proposal and USD1.20 qualified rate remains EUR100 underlying exposure and USD120 valuation only.

Apply [N](../../TREASURY-ACCEPTANCE-157.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
