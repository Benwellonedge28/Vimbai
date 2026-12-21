# Ownership

This file owns the condition contract in Financial Instruments `contractual_terms/conditions`. Planned Rust target: `src/contractual_terms/conditions/condition.rs`. See pinned [Financial Instruments design](../../../FINANCIAL-INSTRUMENTS.md) at source line 667. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../../FINANCIAL-INSTRUMENTS.md) at source line 667; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Distinguish required trigger and owner-confirmed condition state. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Separate condition identity from observed outcome even when human labels coincide.

# Integration

```text
Approved condition definitions and observations
   ↓
condition
   ↓
Qualified term conditions
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid contractual terms/conditions records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by contract edition, payment role and exact dated leg order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked Common arithmetic and approved Calendar references; preserve mismatched or unavailable owner terms explicitly.

# Errors

Use typed UnsupportedConvention / MissingTerms / CurrencyMismatch / ConditionUnconfirmed outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `condition_ref`, `observable_ref`, `basis`, `threshold`, `edition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Two conditions share label Pending but IDs C1 and C2; result for C1 cannot fill outcome of C2.

See [D142-B](../../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-b) (NotRun). Separate due, actual and approved terms; wrong date, currency or role must not qualify. Include one explicit violation of the file-level invariant and compare scoped outcomes.
