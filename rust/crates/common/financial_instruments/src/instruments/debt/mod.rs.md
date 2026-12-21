# Ownership

This file owns the instruments / debt module surface contract in Financial Instruments `instruments/debt`. Planned Rust target: `src/instruments/debt/mod.rs`. See pinned [Financial Instruments design](../../../FINANCIAL-INSTRUMENTS.md) at source line 450. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../../FINANCIAL-INSTRUMENTS.md) at source line 450; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `debt_instrument`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Compose bonds, debentures, notes and money-market namespaces without merging their family identifiers. Explicit child contracts: `bonds/mod.rs`, `debentures/mod.rs`, `debt_instrument.rs`, `money_market/mod.rs`, `notes/mod.rs`.

# Integration

```text
Debt term and issuer owners
   ↓
instruments / debt module surface
   ↓
Debt instrument descriptors
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid instruments/debt records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by instrument family, issue/class and applicable approved term revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded descriptor inputs and no external operational side effects, credentials or funds operations.

# Errors

Use typed UnsupportedFamily / UnqualifiedUnderlying / StaleTerms / UnavailableEvidence outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `instrument_id`, `issue_ref`, `principal`, `basis`, `term_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Read two same-named debt members, one bond and one note; preserve both family tags and IDs.

See [D142-C](../../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-c) (NotRun). Hold display label constant and vary approved stable instrument and required term evidence. Assert no execution. Include one explicit violation of the file-level invariant and compare scoped outcomes.
