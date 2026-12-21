<!-- Conversion module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the foreign exchange / conversion module surface contract for Treasury `foreign_exchange/conversion`. The pinned owner design declares `src/foreign_exchange/conversion/mod.rs` at line 596.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Use approved source, quote direction, exact value and cutoff; missing rate does not equal 1. Keep exposure and hypothetical or independently evidenced hedge separate. No trade, order submission or settlement instructions. Expose declared child interfaces: `conversion_confirmation.rs`, `conversion_proposal.rs`, `conversion_quote.rs`, `conversion_reconciliation.rs`, `conversion_request.rs`. Import is inert and cannot approve or move money. Verify these unchanged named child design contracts: `conversion_confirmation.rs`, `conversion_proposal.rs`, `conversion_quote.rs`, `conversion_reconciliation.rs`, `conversion_request.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
qualified FX source and scoped exposure facts
   ↓
Conversion module composition
   ↓
converted analytical view and hedging review
~~~

# Scalability

No semantic limit is imposed on eligible foreign exchange / conversion module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuoteUnavailable`, `QuoteDirectionMismatch`, `ExposureUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `QuoteRef`, `QuoteDirection`, `CurrencyPair`, `QuoteEdition`, `AsOf`, `SourceAmount`, `ConvertedView`, `ExposureRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 100 plus EUR 100 remain separate unless the intended view has a qualified rate of 1.20 USD/EUR; then USD 220 is a view only, not a conversion or hedge. Exercise `conversion_confirmation.rs`, `conversion_proposal.rs`, `conversion_quote.rs`, `conversion_reconciliation.rs`, `conversion_request.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
