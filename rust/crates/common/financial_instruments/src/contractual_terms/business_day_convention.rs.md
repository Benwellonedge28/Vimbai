# Ownership

This file owns the business day convention contract in Financial Instruments `contractual_terms`. Planned Rust target: `src/contractual_terms/business_day_convention.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 660. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 660; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Resolve pinned named convention without implicit following. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Record Calendar convention identity and version rather than guessing from region names.

# Integration

```text
Approved contracts, issuer and Calendar data
   ↓
business day convention
   ↓
Versioned terms reference
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid contractual terms records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by contract edition, payment role and exact dated leg order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked Common arithmetic and approved Calendar references; preserve mismatched or unavailable owner terms explicitly.

# Errors

Use typed UnsupportedConvention / MissingTerms / CurrencyMismatch / ConditionUnconfirmed outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `term_ref`, `instrument_id`, `edition`, `unit`, `calendar_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): A convention reference C2 has only C1 available; assert MissingTerms instead of approving C1.

See [D142-B](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-b) (NotRun). Separate due, actual and approved terms; wrong date, currency or role must not qualify. Include one explicit violation of the file-level invariant and compare scoped outcomes.
