# Ownership

This file owns the rights module surface contract in Financial Instruments `rights`. Planned Rust target: `src/rights/mod.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 706. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 706; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `conversion_right`, `dividend_right`, `financial_right`, `liquidation_right`, `participation_right`, `payment_right`, `redemption_right`, `subscription_right`, `transfer_right`, `voting_right`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Keep subscription right, voting right and financial-right references independently typed. Explicit child contracts: `conversion_right.rs`, `dividend_right.rs`, `financial_right.rs`, `liquidation_right.rs`, `participation_right.rs`, `payment_right.rs`, `redemption_right.rs`, `subscription_right.rs`, `transfer_right.rs`, `voting_right.rs`.

# Integration

```text
Approved issue/class terms
   ↓
rights module surface
   ↓
Instrument rights views
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid rights records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by contract edition, payment role and exact dated leg order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked Common arithmetic and approved Calendar references; preserve mismatched or unavailable owner terms explicitly.

# Errors

Use typed UnsupportedConvention / MissingTerms / CurrencyMismatch / ConditionUnconfirmed outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `right_ref`, `term_rev`, `holder_capacity`, `scope`, `condition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Input a voting right and payment right with same label; query each exact kind without inferring realized outcome.

See [D142-B](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-b) (NotRun). Separate due, actual and approved terms; wrong date, currency or role must not qualify. Include one explicit violation of the file-level invariant and compare scoped outcomes.
