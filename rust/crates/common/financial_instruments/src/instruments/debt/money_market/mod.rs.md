# Ownership

This file owns the instruments / debt / money market module surface contract in Financial Instruments `instruments/debt/money_market`. Planned Rust target: `src/instruments/debt/money_market/mod.rs`. See pinned [Financial Instruments design](../../../../FINANCIAL-INSTRUMENTS.md) at source line 479. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../../../FINANCIAL-INSTRUMENTS.md) at source line 479; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `bankers_acceptance`, `commercial_paper`, `short_term_note`, `treasury_bill`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Bankers acceptance and short-term note remain distinct types even when maturity dates coincide. Explicit child contracts: `bankers_acceptance.rs`, `commercial_paper.rs`, `short_term_note.rs`, `treasury_bill.rs`.

# Integration

```text
Approved short-term instrument owners
   ↓
instruments / debt / money market module surface
   ↓
Money-market definitions
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid instruments/debt/money market records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by instrument family, issue/class and applicable approved term revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded descriptor inputs and no external operational side effects, credentials or funds operations.

# Errors

Use typed UnsupportedFamily / UnqualifiedUnderlying / StaleTerms / UnavailableEvidence outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `instrument_id`, `issuer_ref`, `term_rev`, `amount_currency`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Read synthetic same-date acceptance and note members; their type tags remain different.

See [D142-C](../../../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-c) (NotRun). Hold display label constant and vary approved stable instrument and required term evidence. Assert no execution. Include one explicit violation of the file-level invariant and compare scoped outcomes.
