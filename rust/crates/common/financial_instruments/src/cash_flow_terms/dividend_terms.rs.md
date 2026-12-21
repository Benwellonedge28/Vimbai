# Ownership

This file owns the dividend terms contract in Financial Instruments `cash_flow_terms`. Planned Rust target: `src/cash_flow_terms/dividend_terms.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 679. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 679; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Bind eligible rights and conditions; no distribution unless independently confirmed. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Keep declared amount, per-unit basis, record date and source edition distinct from settled cash.

# Integration

```text
Approved contract and Calendar terms
   ↓
dividend terms
   ↓
Contractual cashflow schedule inputs
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid cash flow terms records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by contract edition, payment role and exact dated leg order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked Common arithmetic and approved Calendar references; preserve mismatched or unavailable owner terms explicitly.

# Errors

Use typed UnsupportedConvention / MissingTerms / CurrencyMismatch / ConditionUnconfirmed outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `leg_ref`, `quantity_or_amount`, `currency`, `period`, `condition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): A synthetic issue's terms say USD 2 per share but record date is unavailable; assert term remains recorded and eligibility remains unresolved.

See [D142-B](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-b) (NotRun). Separate due, actual and approved terms; wrong date, currency or role must not qualify. Include one explicit violation of the file-level invariant and compare scoped outcomes.
