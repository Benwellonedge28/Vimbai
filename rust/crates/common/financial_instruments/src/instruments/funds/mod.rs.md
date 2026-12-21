# Ownership

This file owns the instruments / funds module surface contract in Financial Instruments `instruments/funds`. Planned Rust target: `src/instruments/funds/mod.rs`. See pinned [Financial Instruments design](../../../FINANCIAL-INSTRUMENTS.md) at source line 566. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../../FINANCIAL-INSTRUMENTS.md) at source line 566; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `exchange_traded_fund`, `fund_interest`, `hedge_fund`, `index_fund`, `money_market_fund`, `mutual_fund`, `private_equity_fund`, `real_estate_investment_trust`, `unit_trust`, `venture_capital_fund`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Private equity and mutual fund descriptor metadata retain distinct reference kinds. Explicit child contracts: `exchange_traded_fund.rs`, `fund_interest.rs`, `hedge_fund.rs`, `index_fund.rs`, `money_market_fund.rs`, `mutual_fund.rs`, `private_equity_fund.rs`, `real_estate_investment_trust.rs`, `unit_trust.rs`, `venture_capital_fund.rs`.

# Integration

```text
Authorized fund and class owners
   ↓
instruments / funds module surface
   ↓
Fund instrument descriptors
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid instruments/funds records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by instrument family, issue/class and applicable approved term revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded descriptor inputs and no external operational side effects, credentials or funds operations.

# Errors

Use typed UnsupportedFamily / UnqualifiedUnderlying / StaleTerms / UnavailableEvidence outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `fund_ref`, `class_ref`, `unit`, `terms_rev`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Two named Fund definitions share a display alias; retrieve each exact kind without synthesizing units held.

See [D142-C](../../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-c) (NotRun). Hold display label constant and vary approved stable instrument and required term evidence. Assert no execution. Include one explicit violation of the file-level invariant and compare scoped outcomes.
