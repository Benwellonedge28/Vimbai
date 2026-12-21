# Ownership

This file owns the instruments / structured module surface contract in Financial Instruments `instruments/structured`. Planned Rust target: `src/instruments/structured/mod.rs`. See pinned [Financial Instruments design](../../../FINANCIAL-INSTRUMENTS.md) at source line 579. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../../FINANCIAL-INSTRUMENTS.md) at source line 579; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `asset_backed`, `collateralised_debt`, `collateralised_loan`, `credit_linked`, `mortgage_backed`, `principal_protected`, `structured_note`, `tranche`, `waterfall_terms`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Keep principal-protection and underlying reference descriptors separate without determining an outcome. Explicit child contracts: `asset_backed.rs`, `collateralised_debt.rs`, `collateralised_loan.rs`, `credit_linked.rs`, `mortgage_backed.rs`, `principal_protected.rs`, `structured_note.rs`, `tranche.rs`, `waterfall_terms.rs`.

# Integration

```text
Approved issue and qualified underlying records
   ↓
instruments / structured module surface
   ↓
Structured instrument descriptors
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid instruments/structured records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by instrument family, issue/class and applicable approved term revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded descriptor inputs and no external operational side effects, credentials or funds operations.

# Errors

Use typed UnsupportedFamily / UnqualifiedUnderlying / StaleTerms / UnavailableEvidence outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `instrument_id`, `tranche_ref`, `terms_rev`, `underlying_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): A synthetic note carries its own principal-protection label but lacks underlying mapping; retain the label and unresolved mapping.

See [D142-C](../../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-c) (NotRun). Hold display label constant and vary approved stable instrument and required term evidence. Assert no execution. Include one explicit violation of the file-level invariant and compare scoped outcomes.
