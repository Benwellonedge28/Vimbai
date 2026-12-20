<!-- Haircut Terms completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the haircut terms contract in Financial Instruments `collateral_terms`. The pinned owner design declares `src/collateral_terms/haircut_terms.rs` at line 736.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Store owner-approved policy and version, not decide valuation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Approved contractual and collateral owners
   ↓
Haircut Terms completeness evidence
   ↓
Instrument collateral metadata
~~~

# Scalability

No semantic limit is imposed on valid collateral terms records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by contract edition, payment role and exact dated leg order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked Common arithmetic and approved Calendar references; preserve mismatched or unavailable owner terms explicitly.

# Errors

Use typed UnsupportedConvention / MissingTerms / CurrencyMismatch / ConditionUnconfirmed outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `collateral_ref`, `eligibility_ref`, `priority_ref`, `effective_at`, `edition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Exact terms without financial effects (NotRun). A floating-rate issue has exact USD1,000 face amount, authorized index+edition, quarterly reset and explicit day-count basis. With index evidence unavailable, leave rate observation unavailable, not fixed or zero. A contracted USD30 coupon is due/eligible only under approved terms, not paid or posted. A separate notional figure must not substitute face principal or custody. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `collateral_ref`, `eligibility_ref`, `priority_ref` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
