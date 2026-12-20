<!-- Financial_Instruments collateral reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the collateral reference contract in Financial Instruments `collateral_terms`. Planned Rust target: `src/collateral_terms/collateral_reference.rs`. See pinned Financial Instruments design at source line 726. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Bind independent collateral identity and owner source, not assets duplicated. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Approved contractual and collateral owners
   ↓
Financial_Instruments collateral reference contract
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

**Proposed; NotRun.** **Exact terms without financial effects (NotRun).** A floating-rate issue has exact USD1,000 face amount, authorized index+edition, quarterly reset and explicit day-count basis. With index evidence unavailable, leave rate observation unavailable, not fixed or zero. A contracted USD30 coupon is due/eligible only under approved terms, not paid or posted. A separate notional figure must not substitute face principal or custody. Verify the collateral reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
