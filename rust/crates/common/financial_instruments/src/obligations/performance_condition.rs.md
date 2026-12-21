# Ownership

This file owns the performance condition contract in Financial Instruments `obligations`. Planned Rust target: `src/obligations/performance_condition.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 726. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 726; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Store eligible measure and required criterion independent of verification. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Performance status is tied to a scoped condition and observed edition.

# Integration

```text
Verified issued terms
   ↓
performance condition
   ↓
Instrument obligation metadata
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid obligations records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by contract edition, payment role and exact dated leg order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked Common arithmetic and approved Calendar references; preserve mismatched or unavailable owner terms explicitly.

# Errors

Use typed UnsupportedConvention / MissingTerms / CurrencyMismatch / ConditionUnconfirmed outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `obligation_ref`, `role`, `term_rev`, `component`, `unit`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Evidence for condition C1 cannot qualify C2; assert C2 remains unknown.

See [D142-B](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-b) (NotRun). Separate due, actual and approved terms; wrong date, currency or role must not qualify. Include one explicit violation of the file-level invariant and compare scoped outcomes.
